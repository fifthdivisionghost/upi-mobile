//! Reading UPI payment links (`upi://pay?...`), the format inside UPI QR codes.

use std::fmt;

use crate::service::parse_amount;

/// Longest link accepted. Real UPI QR codes are far shorter; the cap keeps pasted text bounded.
const MAX_LINK_BYTES: usize = 2048;
const MAX_NAME_CHARS: usize = 99;
const MAX_NOTE_CHARS: usize = 80;

/// The payment details a UPI link asks for. Nothing here is verified with a bank.
#[derive(Clone, Debug, PartialEq)]
pub struct PaymentLink {
    /// The payee's UPI ID (`pa`).
    pub address: String,
    /// The name the link gives for the payee (`pn`). The bank's registered name may differ.
    pub name: Option<String>,
    /// A fixed amount in paise (`am`). When present, the payer cannot change it.
    pub paise: Option<u64>,
    /// The payee's note (`tn`).
    pub note: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkError {
    NotUpi,
    Damaged,
    MissingPayee,
    InvalidPayee,
    InvalidAmount,
    NotRupees,
}

impl fmt::Display for LinkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NotUpi => "This isn’t a UPI payment link. It should start with upi://pay.",
            Self::Damaged => "This link is damaged or incomplete. Ask the payee for a new one.",
            Self::MissingPayee => "This link has no UPI ID to pay.",
            Self::InvalidPayee => "The UPI ID in this link isn’t valid.",
            Self::InvalidAmount => "The amount in this link isn’t valid.",
            Self::NotRupees => "This link asks for a currency other than rupees.",
        })
    }
}

impl PaymentLink {
    pub fn parse(input: &str) -> Result<Self, LinkError> {
        let input = input.trim();
        if input.len() > MAX_LINK_BYTES {
            return Err(LinkError::Damaged);
        }
        let query = strip_prefix_ignore_case(input, "upi://pay")
            .and_then(|rest| match rest {
                "" => Some(""),
                _ => rest.strip_prefix('?'),
            })
            .ok_or(LinkError::NotUpi)?;

        let mut address = None;
        let mut name = None;
        let mut amount = None;
        let mut currency = None;
        let mut note = None;
        let mut seen: Vec<String> = Vec::new();
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let key = key.to_ascii_lowercase();
            // A repeated field could show one payee and pay another, so it is never accepted.
            if seen.contains(&key) {
                return Err(LinkError::Damaged);
            }
            let value = decode(value).ok_or(LinkError::Damaged)?;
            match key.as_str() {
                "pa" => address = Some(value),
                "pn" => name = Some(value),
                "am" => amount = Some(value),
                "cu" => currency = Some(value),
                "tn" => note = Some(value),
                // Other fields, such as merchant codes and signatures, are for the bank.
                _ => {}
            }
            seen.push(key);
        }

        let address = address
            .filter(|value| !value.is_empty())
            .ok_or(LinkError::MissingPayee)?;
        if !valid_address(&address) {
            return Err(LinkError::InvalidPayee);
        }
        if currency.is_some_and(|currency| !currency.eq_ignore_ascii_case("INR")) {
            return Err(LinkError::NotRupees);
        }
        let paise = match amount.filter(|value| !value.is_empty()) {
            Some(value) => Some(parse_amount(&value).ok_or(LinkError::InvalidAmount)?),
            None => None,
        };
        Ok(Self {
            address,
            name: text(name, MAX_NAME_CHARS)?,
            paise,
            note: text(note, MAX_NOTE_CHARS)?,
        })
    }
}

fn strip_prefix_ignore_case<'a>(input: &'a str, prefix: &str) -> Option<&'a str> {
    let head = input.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &input[prefix.len()..])
}

/// A UPI ID: `name@handle`, with letters, digits, dots, hyphens and underscores before the `@`
/// and letters and digits after it.
fn valid_address(address: &str) -> bool {
    let Some((local, handle)) = address.split_once('@') else {
        return false;
    };
    (1..=64).contains(&local.len())
        && (2..=64).contains(&handle.len())
        && local
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
        && handle.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Optional display text: trimmed, empty treated as absent, no control characters, bounded length.
fn text(value: Option<String>, max_chars: usize) -> Result<Option<String>, LinkError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.chars().any(char::is_control) || value.chars().count() > max_chars {
        return Err(LinkError::Damaged);
    }
    Ok((!value.is_empty()).then(|| value.to_owned()))
}

/// Decodes a query value: `+` is a space and `%XX` is a byte. The result must be UTF-8.
fn decode(value: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(value.len());
    let mut input = value.bytes();
    while let Some(byte) = input.next() {
        bytes.push(match byte {
            b'+' => b' ',
            b'%' => {
                let high = (input.next()? as char).to_digit(16)?;
                let low = (input.next()? as char).to_digit(16)?;
                (high * 16 + low) as u8
            }
            _ => byte,
        });
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_merchant_link_with_a_fixed_amount() {
        let link = PaymentLink::parse(
            "upi://pay?pa=cedar.studio@okbank&pn=Cedar%20Studio&am=450.00&cu=INR&tn=Order+42&mc=5812",
        )
        .unwrap();
        assert_eq!(
            link,
            PaymentLink {
                address: "cedar.studio@okbank".into(),
                name: Some("Cedar Studio".into()),
                paise: Some(45_000),
                note: Some("Order 42".into()),
            }
        );
    }

    #[test]
    fn a_link_without_an_amount_leaves_it_to_the_payer() {
        let link = PaymentLink::parse("  UPI://PAY?PA=9876543210@ybl  ").unwrap();
        assert_eq!(link.address, "9876543210@ybl");
        assert_eq!((link.name, link.paise, link.note), (None, None, None));
        assert_eq!(
            PaymentLink::parse("upi://pay?pa=a@bank&am=&pn=")
                .unwrap()
                .paise,
            None
        );
    }

    #[test]
    fn decodes_non_ascii_names() {
        let link =
            PaymentLink::parse("upi://pay?pa=a@bank&pn=%E0%A4%AE%E0%A5%80%E0%A4%B0%E0%A4%BE")
                .unwrap();
        assert_eq!(link.name.as_deref(), Some("मीरा"));
    }

    #[test]
    fn rejects_text_that_is_not_a_upi_payment_link() {
        for input in [
            "",
            "https://example.com/pay?pa=a@bank",
            "upi://mandate?pa=a@bank",
            "upi://payment?pa=a@bank",
            "pa=a@bank",
        ] {
            assert_eq!(PaymentLink::parse(input), Err(LinkError::NotUpi), "{input}");
        }
    }

    #[test]
    fn rejects_missing_and_invalid_upi_ids() {
        assert_eq!(
            PaymentLink::parse("upi://pay"),
            Err(LinkError::MissingPayee)
        );
        assert_eq!(
            PaymentLink::parse("upi://pay?pn=Someone"),
            Err(LinkError::MissingPayee)
        );
        for address in [
            "nobody",
            "@bank",
            "a@b",
            "a@ba.nk",
            "a b@bank",
            "a@bank@bank",
            "a%40x@bank",
        ] {
            let link = format!("upi://pay?pa={address}");
            assert_eq!(
                PaymentLink::parse(&link),
                Err(LinkError::InvalidPayee),
                "{address}"
            );
        }
    }

    #[test]
    fn rejects_invalid_amounts_and_other_currencies() {
        for amount in ["0", "0.00", "-5", "1.234", "1,000", "abc"] {
            let link = format!("upi://pay?pa=a@bank&am={amount}");
            assert_eq!(
                PaymentLink::parse(&link),
                Err(LinkError::InvalidAmount),
                "{amount}"
            );
        }
        assert_eq!(
            PaymentLink::parse("upi://pay?pa=a@bank&am=5&cu=USD"),
            Err(LinkError::NotRupees)
        );
        assert_eq!(
            PaymentLink::parse("upi://pay?pa=a@bank&cu=inr")
                .unwrap()
                .paise,
            None
        );
    }

    #[test]
    fn rejects_damaged_or_ambiguous_links() {
        for input in [
            // A second payee could be shown while the first is paid.
            "upi://pay?pa=a@bank&pa=b@bank",
            "upi://pay?pa=a@bank&PA=b@bank",
            "upi://pay?pa=a@bank&pn=%ZZ",
            "upi://pay?pa=a@bank&pn=%E0%A4",
            "upi://pay?pa=a@bank&pn=Line%0Abreak",
            "upi://pay?pa=a@bank&am=1%",
        ] {
            assert_eq!(
                PaymentLink::parse(input),
                Err(LinkError::Damaged),
                "{input}"
            );
        }
        let long_note = format!("upi://pay?pa=a@bank&tn={}", "x".repeat(MAX_NOTE_CHARS + 1));
        assert_eq!(PaymentLink::parse(&long_note), Err(LinkError::Damaged));
        let huge = format!("upi://pay?pa=a@bank&x={}", "x".repeat(MAX_LINK_BYTES));
        assert_eq!(PaymentLink::parse(&huge), Err(LinkError::Damaged));
    }
}
