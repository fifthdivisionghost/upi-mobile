use dioxus::prelude::*;

use crate::{
    components::{Action, Panel, ReviewDialog, focus_on_mount},
    service::{Recipient, ServiceError, SimulationFuture, Transaction, money, parse_amount},
};

const AMOUNT_ERROR: &str =
    "Enter a positive amount within your demo balance, with up to two decimal places.";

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
    amount: String,
    error: Option<String>,
    /// Set when the camera step replaces a later step, whose focused button has just disappeared.
    returned: bool,
}

impl Default for ScanFlow {
    fn default() -> Self {
        Self {
            step: Step::Camera,
            amount: String::new(),
            error: None,
            returned: false,
        }
    }
}

impl ScanFlow {
    fn choose_demo_recipient(&mut self) {
        if self.step == Step::Camera {
            self.error = None;
            self.step = Step::Amount;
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
        match parse_amount(&self.amount) {
            Some(paise) if paise <= balance => {
                self.error = None;
                self.step = Step::Review(paise);
            }
            _ => self.error = Some(AMOUNT_ERROR.into()),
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
    on_simulate: Callback<u64, SimulationFuture>,
    on_busy: EventHandler<bool>,
    on_recorded: EventHandler<()>,
    on_view_activity: EventHandler<String>,
) -> Element {
    let mut flow = use_signal(ScanFlow::default);
    let ScanFlow {
        step,
        amount,
        error,
        returned,
    } = flow();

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
            },
            Step::Amount => rsx! {
                Panel {
                    small { "Demo recipient · {recipient.reference}" }
                    h2 { tabindex: "-1", onmounted: focus_on_mount, "{recipient.name}" }
                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            flow.write().review(balance);
                        },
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
                        small { "Simulated payment · {recipient.reference}" }
                        p { class: "receipt-summary",
                            strong { "{money(paise)}" }
                            "To {recipient.name}"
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
                                    on_busy.call(true);
                                    let simulation = on_simulate.call(paise);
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
                                "Edit amount"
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
    use crate::service::Direction;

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

    #[test]
    fn a_late_outcome_is_ignored_outside_a_simulation() {
        let mut flow = reviewing("5", 10_000);
        flow.finish_simulation(Ok(receipt(500)));
        assert_eq!(flow.step, Step::Review(500));
    }
}
