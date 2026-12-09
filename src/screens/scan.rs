use dioxus::prelude::*;

use crate::{
    components::{Action, Panel, ReviewDialog, focus_on_mount},
    service::{Recipient, SimulationFuture, Transaction, money, parse_amount},
};

#[derive(Clone, PartialEq)]
enum Step {
    Camera,
    Amount,
    Review(u64),
    Submitting(u64),
    Result(Transaction),
}

#[component]
pub fn Scan(
    recipient: Recipient,
    balance: u64,
    on_simulate: Callback<u64, SimulationFuture>,
    on_recorded: EventHandler<()>,
    on_view_activity: EventHandler<String>,
) -> Element {
    let mut step = use_signal(|| Step::Camera);
    let mut amount = use_signal(String::new);
    let mut error = use_signal(|| None::<&'static str>);

    rsx! {
        h1 { "Scan & pay" }
        match step() {
            Step::Camera => rsx! {
                Panel {
                    div { class: "viewfinder", "aria-hidden": "true", span { "▣" } }
                    h2 { "Camera unavailable" }
                    p { "QR scanning isn’t enabled in this build. Camera permission hasn’t been requested." }
                    Action { label: "Use demo QR recipient", primary: true, on_press: move |_| step.set(Step::Amount) }
                }
            },
            Step::Amount => rsx! {
                Panel {
                    small { "Demo recipient · {recipient.reference}" }
                    h2 { tabindex: "-1", onmounted: focus_on_mount, "{recipient.name}" }
                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            match parse_amount(&amount()) {
                                Some(paise) if paise <= balance => {
                                    error.set(None);
                                    step.set(Step::Review(paise));
                                }
                                _ => error.set(Some("Enter a positive amount within your demo balance, with up to two decimal places.")),
                            }
                        },
                        label { class: "field", "Amount (₹)",
                            input {
                                r#type: "text", inputmode: "decimal", value: "{amount}", placeholder: "0.00",
                                "aria-describedby": if error().is_some() { "demo-limit amount-error" } else { "demo-limit" },
                                "aria-invalid": if error().is_some() { "true" } else { "false" },
                                oninput: move |event| { amount.set(event.value()); error.set(None); }
                            }
                        }
                        small { id: "demo-limit", "Available in demo balance: {money(balance)}" }
                        if let Some(message) = error() {
                            p { id: "amount-error", class: "error", role: "alert", "{message}" }
                        }
                        button { class: "button primary", r#type: "submit", "Review simulation" }
                    }
                }
                Action { label: "Back to scan", on_press: move |_| { error.set(None); step.set(Step::Camera); } }
            },
            Step::Review(paise) | Step::Submitting(paise) => {
                let submitting = matches!(step(), Step::Submitting(_));
                rsx! {
                    ReviewDialog { title: "Review payment",
                        small { "Simulated payment · {recipient.reference}" }
                        p { "Send {money(paise)} to {recipient.name} in the demo." }
                        p { "This uses the demo balance and moves no money." }
                        if let Some(message) = error() {
                            p { class: "error", role: "alert", "{message}" }
                        }
                        div { class: "actions",
                            button {
                                class: "button primary", r#type: "button", disabled: submitting,
                                onclick: move |_| {
                                    if !matches!(step(), Step::Review(_)) { return; }
                                    error.set(None);
                                    step.set(Step::Submitting(paise));
                                    let simulation = on_simulate.call(paise);
                                    spawn(async move {
                                        match simulation.await {
                                            Ok(transaction) => {
                                                step.set(Step::Result(transaction));
                                                on_recorded.call(());
                                            }
                                            Err(message) => {
                                                error.set(Some(message));
                                                step.set(Step::Review(paise));
                                            }
                                        }
                                    });
                                },
                                if submitting { "Simulating…" } else { "Simulate payment" }
                            }
                            button {
                                class: "button", r#type: "button", disabled: submitting,
                                onclick: move |_| { error.set(None); step.set(Step::Amount); },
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
                            " · {transaction.name}"
                        }
                        p { "Added to demo activity. No money moved." }
                    }
                    div { class: "actions",
                        Action { label: "View in Activity", primary: true, on_press: move |_| on_view_activity.call(transaction.id.clone()) }
                        Action { label: "Start another simulation", on_press: move |_| { amount.set(String::new()); step.set(Step::Camera); } }
                    }
                }
            },
        }
    }
}
