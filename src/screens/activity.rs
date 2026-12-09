use dioxus::prelude::*;

use crate::{
    components::{Action, Panel, StateMessage, TransactionRow},
    service::{Direction, Transaction},
};

#[component]
pub fn Activity(
    transactions: Vec<Transaction>,
    #[props(!optional)] receipt_reference: Option<String>,
) -> Element {
    let mut query = use_signal(|| receipt_reference.clone().unwrap_or_default());
    let mut selected_receipt = use_signal(|| receipt_reference);
    let mut filter = use_signal(|| None::<Direction>);

    if transactions.is_empty() {
        return rsx! {
            h1 { "Activity" }
            StateMessage { title: "No transactions yet", message: "Simulated payments will appear here." }
        };
    }

    let normalized = query().trim().to_lowercase();
    let selected = selected_receipt();
    let direction_filter = filter();
    let filtered: Vec<_> = transactions
        .into_iter()
        .filter(|item| {
            direction_filter.is_none_or(|direction| direction == item.direction)
                && match &selected {
                    Some(reference) => item.id == *reference,
                    None => {
                        item.name.to_lowercase().contains(&normalized)
                            || item.id.to_lowercase().contains(&normalized)
                    }
                }
        })
        .collect();

    rsx! {
        h1 { "Activity" }
        Panel {
            label { class: "field",
                "Search transactions"
                input {
                    r#type: "search", value: "{query}", placeholder: "Name or reference",
                    oninput: move |event| {
                        query.set(event.value());
                        selected_receipt.set(None);
                    }
                }
            }
            if !normalized.is_empty() {
                Action { label: "Clear search", on_press: move |_| {
                    query.set(String::new());
                    selected_receipt.set(None);
                } }
            }
            div { class: "filters", role: "group", "aria-label": "Transaction direction",
                for (label, direction) in [("All", None), ("Incoming", Some(Direction::Incoming)), ("Outgoing", Some(Direction::Outgoing))] {
                    button {
                        key: "{label}", r#type: "button",
                        "aria-pressed": if filter() == direction { "true" } else { "false" },
                        onclick: move |_| filter.set(direction), "{label}"
                    }
                }
            }
        }
        if filtered.is_empty() {
            StateMessage { title: "No matching transactions", message: "Try a different name, reference, or filter." }
        } else {
            Panel {
                for transaction in filtered {
                    TransactionRow {
                        key: "{transaction.id}",
                        expanded: selected.as_ref() == Some(&transaction.id),
                        transaction
                    }
                }
            }
        }
    }
}
