use dioxus::prelude::*;

use crate::service::{Direction, Transaction, money};

pub async fn focus_on_mount(event: MountedEvent) {
    // Some renderers do not implement programmatic focus.
    let _ = event.set_focus(true).await;
}

#[component]
pub fn Panel(children: Element) -> Element {
    rsx! { div { class: "panel", {children} } }
}

#[component]
pub fn ReviewDialog(
    title: &'static str,
    on_dismiss: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        dialog { open: true, class: "panel review-dialog", "aria-label": title,
            // An `open` dialog is non-modal, so the browser does not handle Escape for it.
            // The key is compared by name because Dioxus 0.7 and 0.8 spell the `Key` variant differently.
            onkeydown: move |event| {
                if event.key().to_string() == "Escape" {
                    on_dismiss.call(());
                }
            },
            h2 { tabindex: "-1", onmounted: focus_on_mount, "{title}" }
            {children}
        }
    }
}

#[component]
pub fn Action(
    label: &'static str,
    #[props(default)] primary: bool,
    icon: Option<&'static str>,
    on_press: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            r#type: "button", class: if primary { "button primary" } else { "button" },
            onclick: move |_| on_press.call(()),
            if let Some(icon) = icon {
                span { class: "action-icon", "aria-hidden": "true", "{icon}" }
            }
            "{label}"
        }
    }
}

#[component]
pub fn StateMessage(
    title: &'static str,
    #[props(into)] message: String,
    #[props(default)] loading: bool,
) -> Element {
    rsx! {
        Panel {
            div { role: "status", class: "state",
                if loading { span { class: "spinner", "aria-hidden": "true" } }
                strong { "{title}" }
                p { "{message}" }
            }
        }
    }
}

#[component]
pub fn TransactionRow(transaction: Transaction, #[props(default)] expanded: bool) -> Element {
    let incoming = transaction.direction == Direction::Incoming;
    let arrow = if incoming { "↙" } else { "↗" };
    let sign = if incoming { "+" } else { "−" };
    let direction = transaction.direction.label();
    let amount = money(transaction.paise);
    rsx! {
        details { class: "transaction", open: expanded,
            summary {
                span { class: "tile", "aria-hidden": "true", "{arrow}" }
                span { class: "row-label",
                    strong { "{transaction.name}" }
                    small { "{direction} · Simulated" }
                }
                strong { class: if incoming { "amount positive" } else { "amount" }, "{sign}{amount}" }
                span { class: "chevron", "aria-hidden": "true", "›" }
            }
            dl { class: "transaction-details",
                dt { "Demo reference" } dd { "{transaction.id}" }
                dt { "Description" } dd { "{transaction.note}" }
                dt { "Status" } dd { "Simulated transaction" }
            }
        }
    }
}
