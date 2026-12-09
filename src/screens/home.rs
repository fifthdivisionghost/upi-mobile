use dioxus::prelude::*;

use crate::{
    components::{Action, Panel, StateMessage, TransactionRow},
    service::{Account, money},
};

#[component]
pub fn Home(
    account: Account,
    name: String,
    on_scan: EventHandler<()>,
    on_activity: EventHandler<()>,
) -> Element {
    let first_name = name.split_whitespace().next().unwrap_or(&name);
    let balance = money(account.paise);
    rsx! {
        h1 { "Hello, {first_name}." }
        section { class: "balance", "aria-label": "Demo account",
            span { class: "balance-label", "Demo balance" }
            strong { class: "balance-value", "{balance}" }
            div { class: "balance-account",
                small { "Demo account" }
                small { class: "balance-reference", "{account.reference}" }
            }
        }
        div { class: "actions home-actions",
            Action { label: "Scan & pay", primary: true, icon: "▣", on_press: on_scan }
            Action { label: "View activity", icon: "⇄", on_press: on_activity }
        }
        section { class: "recent-activity", "aria-label": "Recent activity",
            h2 { "Recent activity" }
            if account.transactions.is_empty() {
                StateMessage { title: "No transactions yet", message: "Simulated payments will appear here." }
            } else {
                Panel {
                    for transaction in account.transactions.into_iter().take(3) {
                        TransactionRow { key: "{transaction.id}", transaction }
                    }
                }
            }
        }
    }
}
