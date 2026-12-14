use dioxus::prelude::*;

use crate::{
    components::{Action, Panel, ReviewDialog, focus_on_mount},
    service::{
        Payment, Recipient, ServiceError, SimulationFuture, Transaction, money, parse_amount,
    },
    upi::PaymentLink,
};

const AMOUNT_ERROR: &str =
    "Enter a positive amount within your demo balance, with up to two decimal places.";
const FIXED_AMOUNT_ERROR: &str = "This link asks for more than your demo balance.";

/// Who the payment goes to: the built-in demo recipient or the payee a UPI link names.
#[derive(Clone, Debug, PartialEq)]
enum Payee {
    Demo,
    Link(PaymentLink),
}

impl Payee {
    fn fixed_amount(&self) -> Option<u64> {
        match self {
            Self::Demo => None,
            Self::Link(link) => link.paise,
        }
    }

    fn recipient(&self, demo: &Recipient) -> Recipient {
        match self {
            Self::Demo => demo.clone(),
            Self::Link(link) => Recipient {
                name: link.name.clone().unwrap_or_else(|| link.address.clone()),
                reference: link.address.clone(),
            },
        }
    }

    fn note(&self) -> String {
        match self {
            Self::Link(PaymentLink {
                note: Some(note), ..
            }) => note.clone(),
            Self::Link(_) => "UPI link payment simulation".into(),
            Self::Demo => "QR payment simulation".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Camera,
    Amount,
    Review(u64),
    Submitting(u64),
    Result(Transaction),
}

/// The Scan & pay steps, kept apart from rendering so every transition can be tested.
#[derive(Clone, Debug, PartialEq)]
struct ScanFlow {
    step: Step,
    payee: Payee,
    link: String,
    amount: String,
    error: Option<String>,
    /// Set when the camera step replaces a later step, whose focused button has just disappeared.
    returned: bool,
}

impl Default for ScanFlow {
    fn default() -> Self {
        Self {
            step: Step::Camera,
            payee: Payee::Demo,
            link: String::new(),
            amount: String::new(),
            error: None,
            returned: false,
        }
    }
}

impl ScanFlow {
    fn choose_demo_recipient(&mut self) {
        if self.step == Step::Camera {
            if self.payee != Payee::Demo {
                self.amount.clear();
            }
            self.payee = Payee::Demo;
            self.error = None;
            self.step = Step::Amount;
        }
    }

    fn set_link(&mut self, value: String) {
        self.link = value;
        self.error = None;
    }

    /// Reads the pasted link. A new payee starts with an empty amount, so nothing carries over by accident.
    fn use_link(&mut self) {
        if self.step != Step::Camera {
            return;
        }
        match PaymentLink::parse(&self.link) {
            Ok(link) => {
                self.payee = Payee::Link(link);
                self.amount.clear();
                self.error = None;
                self.step = Step::Amount;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn back_to_scan(&mut self) {
        if self.step == Step::Amount {
            self.error = None;
            self.step = Step::Camera;
            self.returned = true;
        }
    }

    fn set_amount(&mut self, value: String) {
        self.amount = value;
        self.error = None;
    }

    fn review(&mut self, balance: u64) {
        if self.step != Step::Amount {
            return;
        }
        let (paise, message) = match self.payee.fixed_amount() {
            Some(paise) => (Some(paise), FIXED_AMOUNT_ERROR),
            None => (parse_amount(&self.amount), AMOUNT_ERROR),
        };
        match paise {
            Some(paise) if paise <= balance => {
                self.error = None;
                self.step = Step::Review(paise);
            }
            _ => self.error = Some(message.into()),
        }
    }

    fn edit_amount(&mut self) {
        if matches!(self.step, Step::Review(_)) {
            self.error = None;
            self.step = Step::Amount;
        }
    }

    /// Returns the amount to simulate, or `None` when a simulation cannot start, such as on a repeated press.
    fn begin_simulation(&mut self) -> Option<u64> {
        let Step::Review(paise) = self.step else {
            return None;
        };
        self.error = None;
        self.step = Step::Submitting(paise);
        Some(paise)
    }

    fn payment(&self, demo: &Recipient, paise: u64) -> Payment {
        Payment {
            recipient: self.payee.recipient(demo),
            paise,
            note: self.payee.note(),
        }
    }

    fn finish_simulation(&mut self, outcome: Result<Transaction, ServiceError>) {
        let Step::Submitting(paise) = self.step else {
            return;
        };
        match outcome {
            Ok(transaction) => self.step = Step::Result(transaction),
            Err(error) => {
                self.error = Some(error.message().into());
                self.step = Step::Review(paise);
            }
        }
    }

    fn start_another(&mut self) {
        if matches!(self.step, Step::Result(_)) {
            *self = Self {
                returned: true,
                ..Self::default()
            };
        }
    }
}

#[component]
pub fn Scan(
    recipient: Recipient,
    balance: u64,
    on_simulate: Callback<Payment, SimulationFuture>,
    on_busy: EventHandler<bool>,
    on_recorded: EventHandler<()>,
    on_view_activity: EventHandler<String>,
) -> Element {
    let mut flow = use_signal(ScanFlow::default);
    let ScanFlow {
        step,
        payee,
        link,
        amount,
        error,
        returned,
    } = flow();
    let to = payee.recipient(&recipient);
    let fixed = payee.fixed_amount();
    let link_note = match &payee {
        Payee::Link(link) => link.note.clone(),
        Payee::Demo => None,
    };

    rsx! {
        h1 { "Scan & pay" }
        match step {
            Step::Camera => rsx! {
                Panel {
                    div { class: "viewfinder", "aria-hidden": "true", span { "▣" } }
                    // On first arrival the tab change focuses `main`; only a return needs its own focus target.
                    h2 {
                        tabindex: "-1",
                        onmounted: move |event| async move {
                            if returned {
                                focus_on_mount(event).await;
                            }
                        },
                        "Camera unavailable"
                    }
                    p { "QR scanning isn’t enabled in this build. Camera permission hasn’t been requested." }
                    Action { label: "Use demo QR recipient", primary: true, on_press: move |_| flow.write().choose_demo_recipient() }
                }
                Panel {
                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            flow.write().use_link();
                        },
                        label { class: "field", "Paste a UPI payment link",
                            input {
                                r#type: "text", inputmode: "url", initial_value: "{link}", placeholder: "upi://pay?pa=…",
                                autocomplete: "off", spellcheck: "false", autocapitalize: "none",
                                "aria-describedby": if error.is_some() { "link-hint link-error" } else { "link-hint" },
                                "aria-invalid": if error.is_some() { "true" } else { "false" },
                                oninput: move |event| flow.write().set_link(event.value())
                            }
                        }
                        small { id: "link-hint", "The payment is still simulated. No money moves." }
                        if let Some(message) = &error {
                            p { id: "link-error", class: "error", role: "alert", "{message}" }
                        }
                        button { class: "button", r#type: "submit", "Use link" }
                    }
                }
            },
            Step::Amount => rsx! {
                Panel {
                    match &payee {
                        Payee::Demo => rsx! { small { "Demo recipient · {to.reference}" } },
                        Payee::Link(_) => rsx! { small { "UPI ID · {to.reference}" } },
                    }
                    h2 { tabindex: "-1", onmounted: focus_on_mount, "{to.name}" }
                    if let Payee::Link(link) = &payee {
                        if link.name.is_some() {
                            p { "This name comes from the link. It hasn’t been checked with a bank in this demo." }
                        } else {
                            p { "The link doesn’t give a name. Check the UPI ID before you pay." }
                        }
                    }
                    if let Some(note) = &link_note {
                        p { "Note: {note}" }
                    }
                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            flow.write().review(balance);
                        },
                        if let Some(paise) = fixed {
                            p { class: "receipt-summary", "aria-describedby": "demo-limit",
                                strong { "{money(paise)}" }
                                "Amount set by the link"
                            }
                        } else {
                        label { class: "field", "Amount (₹)",
                            // `initial_value` fills the field when it appears, such as after Edit amount,
                            // but never overwrites typing. A bound `value` can drop keystrokes that arrive mid-render.
                            input {
                                r#type: "text", inputmode: "decimal", initial_value: "{amount}", placeholder: "0.00",
                                "aria-describedby": if error.is_some() { "demo-limit amount-error" } else { "demo-limit" },
                                "aria-invalid": if error.is_some() { "true" } else { "false" },
                                oninput: move |event| flow.write().set_amount(event.value())
                            }
                        }
                        }
                        small { id: "demo-limit", "Available in demo balance: {money(balance)}" }
                        if let Some(message) = &error {
                            p { id: "amount-error", class: "error", role: "alert", "{message}" }
                        }
                        button { class: "button primary", r#type: "submit", "Review simulation" }
                    }
                }
                Action { label: "Back to scan", on_press: move |_| flow.write().back_to_scan() }
            },
            Step::Review(paise) | Step::Submitting(paise) => {
                let submitting = matches!(step, Step::Submitting(_));
                rsx! {
                    ReviewDialog { title: "Review payment", on_dismiss: move |_| flow.write().edit_amount(),
                        small { "Simulated payment · {to.reference}" }
                        p { class: "receipt-summary",
                            strong { "{money(paise)}" }
                            "To {to.name}"
                        }
                        if let Some(note) = &link_note {
                            p { "Note: {note}" }
                        }
                        p { "This uses the demo balance and moves no money." }
                        if let Some(message) = &error {
                            p { class: "error", role: "alert", "{message}" }
                        }
                        div { class: "actions",
                            button {
                                class: "button primary", r#type: "button", disabled: submitting,
                                onclick: move |_| {
                                    let Some(paise) = flow.write().begin_simulation() else {
                                        return;
                                    };
                                    let payment = flow.peek().payment(&recipient, paise);
                                    on_busy.call(true);
                                    let simulation = on_simulate.call(payment);
                                    spawn(async move {
                                        let outcome = simulation.await;
                                        let recorded = outcome.is_ok();
                                        flow.write().finish_simulation(outcome);
                                        on_busy.call(false);
                                        if recorded {
                                            on_recorded.call(());
                                        }
                                    });
                                },
                                if submitting { "Simulating…" } else { "Simulate payment" }
                            }
                            button {
                                class: "button", r#type: "button", disabled: submitting,
                                onclick: move |_| flow.write().edit_amount(),
                                if fixed.is_some() { "Back" } else { "Edit amount" }
                            }
                        }
                    }
                }
            },
            Step::Result(transaction) => rsx! {
                Panel {
                    div { class: "receipt-status", role: "status",
                        small { "Demo receipt · {transaction.id}" }
                        h2 { tabindex: "-1", onmounted: focus_on_mount,
                            span { class: "receipt-check", "aria-hidden": "true", "✓" }
                            "Simulation complete"
                        }
                        p { class: "receipt-summary",
                            strong { "{money(transaction.paise)}" }
                            "To {transaction.name}"
                        }
                        p { "Added to demo activity. No money moved." }
                    }
                    div { class: "actions",
                        Action { label: "View in Activity", primary: true, on_press: move |_| on_view_activity.call(transaction.id.clone()) }
                        Action { label: "Start another simulation", on_press: move |_| flow.write().start_another() }
                    }
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{service::Direction, upi::LinkError};

    fn receipt(paise: u64) -> Transaction {
        Transaction {
            id: "DEMO-105".into(),
            name: "Cedar Studio".into(),
            note: "QR payment simulation".into(),
            paise,
            direction: Direction::Outgoing,
        }
    }

    fn reviewing(amount: &str, balance: u64) -> ScanFlow {
        let mut flow = ScanFlow::default();
        flow.choose_demo_recipient();
        flow.set_amount(amount.into());
        flow.review(balance);
        flow
    }

    #[test]
    fn completes_a_simulated_payment_and_starts_over() {
        let mut flow = reviewing("12.50", 10_000);
        assert_eq!(flow.step, Step::Review(1_250));
        assert_eq!(flow.begin_simulation(), Some(1_250));
        assert_eq!(flow.step, Step::Submitting(1_250));
        flow.finish_simulation(Ok(receipt(1_250)));
        assert_eq!(flow.step, Step::Result(receipt(1_250)));
        flow.start_another();
        assert_eq!(flow.step, Step::Camera);
        assert_eq!(flow.amount, "");
        assert!(flow.returned);
    }

    #[test]
    fn only_a_return_to_the_camera_step_is_marked() {
        let mut flow = ScanFlow::default();
        assert!(!flow.returned);
        flow.choose_demo_recipient();
        flow.back_to_scan();
        assert_eq!(flow.step, Step::Camera);
        assert!(flow.returned);
    }

    #[test]
    fn dismissing_the_review_keeps_the_entered_amount() {
        let mut flow = reviewing("5", 10_000);
        flow.edit_amount();
        assert_eq!(flow.step, Step::Amount);
        assert_eq!(flow.amount, "5");
    }

    #[test]
    fn rejects_invalid_amounts_and_amounts_over_the_balance() {
        for amount in ["", "0", "abc", "1.234", "100.01"] {
            let flow = reviewing(amount, 10_000);
            assert_eq!(flow.step, Step::Amount, "{amount}");
            assert_eq!(flow.error.as_deref(), Some(AMOUNT_ERROR), "{amount}");
        }
        assert_eq!(reviewing("100", 10_000).step, Step::Review(10_000));
    }

    #[test]
    fn typing_clears_the_amount_error() {
        let mut flow = reviewing("", 10_000);
        flow.set_amount("5".into());
        assert_eq!(flow.error, None);
    }

    #[test]
    fn a_repeated_press_starts_only_one_simulation() {
        let mut flow = reviewing("5", 10_000);
        assert_eq!(flow.begin_simulation(), Some(500));
        assert_eq!(flow.begin_simulation(), None);
        flow.edit_amount();
        assert_eq!(flow.step, Step::Submitting(500));
    }

    #[test]
    fn a_rejected_simulation_returns_to_review_with_the_service_message() {
        let mut flow = reviewing("5", 10_000);
        flow.begin_simulation();
        flow.finish_simulation(Err(ServiceError::new("Demo service is busy.")));
        assert_eq!(flow.step, Step::Review(500));
        assert_eq!(flow.error.as_deref(), Some("Demo service is busy."));
        assert_eq!(flow.begin_simulation(), Some(500));
        assert_eq!(flow.error, None);
    }

    fn demo() -> Recipient {
        Recipient {
            name: "Cedar Studio".into(),
            reference: "DEMO-QR-01".into(),
        }
    }

    fn with_link(link: &str) -> ScanFlow {
        let mut flow = ScanFlow::default();
        flow.set_link(link.into());
        flow.use_link();
        flow
    }

    #[test]
    fn a_link_with_an_amount_pays_exactly_that_amount() {
        let mut flow =
            with_link("upi://pay?pa=juniper@okbank&pn=Juniper%20Coffee&am=180.00&tn=Table%204");
        assert_eq!(flow.step, Step::Amount);
        flow.set_amount("1".into());
        flow.review(100_000);
        assert_eq!(flow.step, Step::Review(18_000));
        assert_eq!(flow.begin_simulation(), Some(18_000));
        assert_eq!(
            flow.payment(&demo(), 18_000),
            Payment {
                recipient: Recipient {
                    name: "Juniper Coffee".into(),
                    reference: "juniper@okbank".into(),
                },
                paise: 18_000,
                note: "Table 4".into(),
            }
        );
    }

    #[test]
    fn a_link_amount_over_the_balance_is_refused() {
        let mut flow = with_link("upi://pay?pa=juniper@okbank&am=500");
        flow.review(10_000);
        assert_eq!(flow.step, Step::Amount);
        assert_eq!(flow.error.as_deref(), Some(FIXED_AMOUNT_ERROR));
    }

    #[test]
    fn a_link_without_an_amount_or_name_uses_the_upi_id() {
        let mut flow = with_link("upi://pay?pa=9876543210@ybl");
        flow.set_amount("25".into());
        flow.review(10_000);
        let payment = flow.payment(&demo(), 2_500);
        assert_eq!(payment.recipient.name, "9876543210@ybl");
        assert_eq!(payment.note, "UPI link payment simulation");
    }

    #[test]
    fn an_invalid_link_stays_on_the_scan_step_with_its_reason() {
        let mut flow = with_link("https://example.com");
        assert_eq!(flow.step, Step::Camera);
        assert_eq!(flow.error, Some(LinkError::NotUpi.to_string()));
        flow.set_link("upi://pay?pa=a@bank".into());
        assert_eq!(flow.error, None);
    }

    #[test]
    fn switching_payees_never_carries_an_amount_over() {
        let mut flow = reviewing("40", 10_000);
        flow.edit_amount();
        flow.back_to_scan();
        flow.set_link("upi://pay?pa=a@bank".into());
        flow.use_link();
        assert_eq!(flow.amount, "");
        flow.set_amount("7".into());
        flow.back_to_scan();
        flow.choose_demo_recipient();
        assert_eq!(
            (flow.payee.clone(), flow.amount.as_str()),
            (Payee::Demo, "")
        );
        assert_eq!(flow.payment(&demo(), 100).recipient, demo());
    }

    #[test]
    fn a_late_outcome_is_ignored_outside_a_simulation() {
        let mut flow = reviewing("5", 10_000);
        flow.finish_simulation(Ok(receipt(500)));
        assert_eq!(flow.step, Step::Review(500));
    }
}
