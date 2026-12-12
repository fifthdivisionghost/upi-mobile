use dioxus::prelude::*;

use crate::{components::Panel, service::PreviewProfile};

#[component]
pub fn Profile(
    profile: PreviewProfile,
    light: bool,
    notifications: bool,
    on_theme: EventHandler<bool>,
    on_notifications: EventHandler<bool>,
) -> Element {
    rsx! {
        h1 { "Profile" }
        Panel {
            div { class: "identity",
                span { class: "tile", "aria-hidden": "true", "{profile.initials}" }
                div { strong { "{profile.name}" } small { "Demo profile" } }
            }
        }
        section {
            h2 { "Preferences" }
            Panel {
                label { class: "preference", "Light appearance",
                    // Styled as switches, so they are announced as switches rather than checkboxes.
                    input { r#type: "checkbox", role: "switch", checked: light, onchange: move |event| on_theme.call(event.checked()) }
                }
                label { class: "preference", "Notification preference",
                    input { r#type: "checkbox", role: "switch", checked: notifications, onchange: move |event| on_notifications.call(event.checked()) }
                }
                small { "Preferences reset when the app closes. Device notifications are unavailable." }
            }
        }
        section {
            h2 { "Information" }
            Panel {
                details { class: "info",
                    summary { "Privacy & security" }
                    p { "The preview uses fictional data held in memory. It never asks for your UPI PIN or OTP." }
                }
                details { class: "info",
                    summary { "Help & support" }
                    p { "To try a payment, open Scan and choose the demo recipient. The result appears in Activity." }
                }
            }
        }
    }
}
