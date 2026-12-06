use std::{cell::RefCell, future::Future, pin::Pin, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Incoming,
    Outgoing,
}

impl Direction {
    pub fn label(self) -> &'static str {
        match self {
            Self::Incoming => "Received",
            Self::Outgoing => "Sent",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transaction {
    pub id: String,
    pub name: String,
    pub note: String,
    pub paise: u64,
    pub direction: Direction,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub reference: String,
    pub paise: u64,
    pub transactions: Vec<Transaction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recipient {
    pub name: String,
    pub reference: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PreviewProfile {
    pub name: String,
    pub initials: String,
}

pub type SimulationFuture = Pin<Box<dyn Future<Output = Result<Transaction, &'static str>>>>;

pub trait PreviewService {
    async fn account(&self) -> Result<Account, &'static str>;
    fn profile(&self) -> PreviewProfile;
    fn recipient(&self) -> Recipient;
    async fn simulate(&self, paise: u64) -> Result<Transaction, &'static str>;
}

#[derive(Clone)]
pub struct MockService(Rc<RefCell<Account>>);

impl Default for MockService {
    fn default() -> Self {
        let transactions = [
            (
                "DEMO-104",
                "Juniper Coffee",
                "Coffee and breakfast",
                38_000,
                Direction::Outgoing,
            ),
            (
                "DEMO-103",
                "Mira Shah",
                "Dinner split",
                125_000,
                Direction::Incoming,
            ),
            (
                "DEMO-102",
                "Northline Books",
                "Book order",
                64_900,
                Direction::Outgoing,
            ),
            (
                "DEMO-101",
                "Ojas Mehta",
                "Weekend trip",
                220_000,
                Direction::Incoming,
            ),
        ]
        .into_iter()
        .map(|(id, name, note, paise, direction)| Transaction {
            id: id.into(),
            name: name.into(),
            note: note.into(),
            paise,
            direction,
        })
        .collect();

        Self(Rc::new(RefCell::new(Account {
            reference: "DEMO-4821".into(),
            paise: 2_485_060,
            transactions,
        })))
    }
}

impl PreviewService for MockService {
    async fn account(&self) -> Result<Account, &'static str> {
        Ok(self.0.borrow().clone())
    }

    fn profile(&self) -> PreviewProfile {
        PreviewProfile {
            name: "Aarav Mehta".into(),
            initials: "AM".into(),
        }
    }

    fn recipient(&self) -> Recipient {
        Recipient {
            name: "Cedar Studio".into(),
            reference: "DEMO-QR-01".into(),
        }
    }

    async fn simulate(&self, paise: u64) -> Result<Transaction, &'static str> {
        let mut account = self.0.borrow_mut();
        if paise == 0 || paise > account.paise {
            return Err("Enter an amount within the available demo balance.");
        }

        let transaction = Transaction {
            id: format!("DEMO-{}", 101 + account.transactions.len()),
            name: self.recipient().name,
            note: "QR payment simulation".into(),
            paise,
            direction: Direction::Outgoing,
        };
        account.paise -= paise;
        account.transactions.insert(0, transaction.clone());
        Ok(transaction)
    }
}

pub fn parse_amount(input: &str) -> Option<u64> {
    let (whole, fraction) = input.trim().split_once('.').unwrap_or((input.trim(), ""));
    if whole.is_empty()
        || !whole.bytes().all(|byte| byte.is_ascii_digit())
        || fraction.len() > 2
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let rupees = whole.parse::<u64>().ok()?.checked_mul(100)?;
    let paise = fraction.parse::<u64>().unwrap_or(0) * if fraction.len() == 1 { 10 } else { 1 };
    rupees.checked_add(paise).filter(|&total| total > 0)
}

pub fn money(paise: u64) -> String {
    let digits = (paise / 100).to_string();
    let mut grouped = String::new();
    for (i, digit) in digits.chars().enumerate() {
        let remaining = digits.len() - i;
        if i != 0 && remaining >= 3 && (remaining - 3).is_multiple_of(2) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("₹{grouped}.{:02}", paise % 100)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };

    fn ready<T>(future: impl Future<Output = T>) -> T {
        match std::pin::pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("mock should resolve immediately"),
        }
    }

    #[test]
    fn parses_exact_paise_and_rejects_invalid_amounts() {
        assert_eq!(parse_amount(" 24.5 "), Some(2450));
        assert_eq!(parse_amount("1.01"), Some(101));
        for invalid in [
            "0",
            "",
            "+10",
            "-1",
            "1e3",
            "1.001",
            "1,000",
            "18446744073709551615",
        ] {
            assert_eq!(parse_amount(invalid), None, "{invalid}");
        }
        assert_eq!(money(12_345_678), "₹1,23,456.78");
    }

    #[test]
    fn simulation_updates_only_the_local_preview_and_rejects_overspending() {
        let service = MockService::default();
        let before = ready(service.account()).unwrap();
        assert!(ready(service.simulate(before.paise + 1)).is_err());
        assert!(ready(service.simulate(0)).is_err());
        assert_eq!(ready(service.account()).unwrap(), before);
        let transaction = ready(service.simulate(100)).unwrap();
        let after = ready(service.account()).unwrap();
        assert_eq!(after.paise, before.paise - 100);
        assert_eq!(after.transactions[0], transaction);
        assert_eq!(transaction.direction, Direction::Outgoing);
        assert!(transaction.id.starts_with("DEMO-"));
        assert_eq!(ready(MockService::default().account()).unwrap(), before);
    }
}
