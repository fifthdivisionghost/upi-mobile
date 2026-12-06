use dioxus::prelude::*;

use crate::{
    components::{Panel, StateMessage, TransactionRow},
    service::{Direction, Transaction},
};

#[component]
pub fn Activity(transactions: Vec<Transaction>) -> Element {
    let mut query = use_signal(String::new);
    let mut filter = use_signal(|| None::<Direction>);
    let normalized = query().trim().to_lowercase();
    let filtered: Vec<_> = transactions
        .into_iter()
        .filter(|item| {
            filter().is_none_or(|direction| direction == item.direction)
                && (item.name.to_lowercase().contains(&normalized)
                    || item.id.to_lowercase().contains(&normalized))
        })
        .collect();

    rsx! {
        h1 { "Activity" }
        label { class: "field",
            "Search transactions"
            input {
                r#type: "search", value: "{query}", placeholder: "Name or demo reference",
                oninput: move |event| query.set(event.value())
            }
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
        if filtered.is_empty() {
            StateMessage { title: "No matching transactions", message: "Try a different name, reference, or filter." }
        } else {
            Panel {
                for transaction in filtered {
                    TransactionRow { key: "{transaction.id}", transaction }
                }
            }
        }
    }
}
