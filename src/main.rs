mod components;
mod screens;
mod service;
mod theme;

use dioxus::prelude::*;

use components::{Action, Panel, StateMessage};
use screens::{Activity, Home, Profile, Scan};
use service::{MockService, PreviewService};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Home,
    Activity,
    Scan,
    Profile,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Home, Self::Activity, Self::Scan, Self::Profile];

    fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Activity => "Activity",
            Self::Scan => "Scan",
            Self::Profile => "Profile",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Home => "⌂",
            Self::Activity => "⇄",
            Self::Scan => "▣",
            Self::Profile => "◎",
        }
    }
}

fn main() {
    #[cfg(any(feature = "mobile", feature = "web"))]
    dioxus::launch(app);

    #[cfg(not(any(feature = "mobile", feature = "web")))]
    {
        let _ = app as fn() -> Element;
        eprintln!("Select a renderer with dx serve --android or dx serve --ios.");
    }
}

fn app() -> Element {
    let mut tab = use_signal(|| Tab::Home);
    let mut light = use_signal(|| false);
    let mut notifications = use_signal(|| false);
    let service = use_hook(MockService::default);
    let mut account = use_resource({
        let service = service.clone();
        move || {
            let service = service.clone();
            async move { service.account().await }
        }
    });
    let active = tab();
    rsx! {
        document::Title { "UPI Preview" }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        style { {theme::STYLES} }
        div { class: if light() { "shell light" } else { "shell" },
            header { class: "top",
                span { class: "brand", span { class: "brand-mark", "aria-hidden": "true", "↗" } "UPI Preview" }
                span { class: "badge", "Demo mode" }
            }
            main { key: "{active.label()}",
                if active == Tab::Profile {
                    Profile {
                        light: light(), notifications: notifications(),
                        on_theme: move |value| light.set(value),
                        on_notifications: move |value| notifications.set(value)
                    }
                } else {
                    match account() {
                        Some(Ok(data)) => match active {
                            Tab::Home => rsx! { Home { account: data, on_scan: move |_| tab.set(Tab::Scan), on_activity: move |_| tab.set(Tab::Activity) } },
                            Tab::Activity => rsx! { Activity { transactions: data.transactions } },
                            Tab::Scan => rsx! { Scan { service: service.clone(), balance: data.paise, on_recorded: move |_| account.restart() } },
                            Tab::Profile => rsx! {},
                        },
                        Some(Err(message)) if !account.pending() => rsx! {
                            StateMessage { title: "Demo data unavailable", message }
                            Panel { Action { label: "Try again", on_press: move |_| account.restart() } }
                        },
                        _ => rsx! { StateMessage { title: "Loading demo data", message: "Getting your preview ready.", loading: true } }
                    }
                }
            }
            nav { "aria-label": "Main navigation",
                for item in Tab::ALL {
                    button {
                        key: "{item.label()}",
                        r#type: "button",
                        "aria-current": if item == active { "page" } else { "false" },
                        onclick: move |_| tab.set(item),
                        span { "aria-hidden": "true", "{item.icon()}" }
                        "{item.label()}"
                    }
                }
            }
        }
    }
}
