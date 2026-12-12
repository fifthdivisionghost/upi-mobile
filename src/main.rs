mod components;
mod screens;
mod service;
mod theme;

use dioxus::prelude::*;

use components::{Action, Panel, StateMessage};
use screens::{Activity, Home, Profile, Scan};
use service::{MockService, PreviewService, SimulationFuture};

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
    #[cfg(feature = "mobile")]
    dioxus::LaunchBuilder::mobile()
        .with_cfg(dioxus::mobile::Config::new().with_custom_index(theme::NATIVE_INDEX.into()))
        .launch(app);

    #[cfg(all(feature = "web", not(feature = "mobile")))]
    dioxus::launch(app);

    #[cfg(not(any(feature = "mobile", feature = "web")))]
    {
        let _ = app as fn() -> Element;
        eprintln!("Select a renderer with dx serve --android or dx serve --ios.");
    }
}

fn app() -> Element {
    preview(use_hook(MockService::default))
}

fn preview(service: impl PreviewService + Clone + 'static) -> Element {
    let tab = use_signal(|| Tab::Home);
    let receipt_reference = use_signal(|| None::<String>);
    let has_navigated = use_signal(|| false);
    let mut main_element = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let mut busy = use_signal(|| false);
    let mut light = use_signal(|| false);
    let mut notifications = use_signal(|| false);
    let mut account = use_resource({
        let service = service.clone();
        move || {
            let service = service.clone();
            async move { service.account().await }
        }
    });
    use_effect(move || {
        let _ = tab();
        if has_navigated()
            && let Some(element) = main_element()
        {
            spawn(async move {
                let _ = element.set_focus(true).await;
            });
        }
    });
    let active = tab();
    let profile = service.profile();
    // Switching tabs and choosing a receipt happen together, so their order cannot matter.
    let show = move |next: Tab, receipt: Option<String>| {
        if busy() || (tab() == next && receipt.is_none()) {
            return;
        }
        let mut has_navigated = has_navigated;
        let mut receipt_reference = receipt_reference;
        let mut tab = tab;
        receipt_reference.set(receipt);
        has_navigated.set(true);
        tab.set(next);
    };
    let navigate = move |next| show(next, None);
    // Leaving Scan mid-simulation would drop its result, so navigation waits for it.
    let navigation_blocked = busy() && active == Tab::Scan;
    rsx! {
        document::Title { "UPI Preview" }
        style { {theme::STYLES} }
        div { class: if light() { "shell light" } else { "shell" },
            header { class: "top",
                span { class: "brand", span { class: "brand-mark", "aria-hidden": "true", "↗" } "UPI Preview" }
                span { class: "badge", "Demo mode" }
            }
            main {
                tabindex: "-1", "aria-label": active.label(),
                onmounted: move |event| main_element.set(Some(event.data())),
                if active == Tab::Profile {
                    Profile {
                        profile,
                        light: light(), notifications: notifications(),
                        on_theme: move |value| light.set(value),
                        on_notifications: move |value| notifications.set(value)
                    }
                } else {
                    match account() {
                        Some(Ok(_)) if active == Tab::Activity && receipt_reference().is_some() && account.pending() => rsx! {
                            StateMessage { title: "Loading demo activity", message: "Finding the simulated transaction.", loading: true }
                        },
                        Some(Ok(data)) => match active {
                            Tab::Home => rsx! { Home { account: data, name: profile.name, on_scan: move |_| navigate(Tab::Scan), on_activity: move |_| navigate(Tab::Activity) } },
                            Tab::Activity => rsx! { Activity { transactions: data.transactions, receipt_reference: receipt_reference() } },
                            Tab::Scan => rsx! {
                                Scan {
                                    recipient: service.recipient(),
                                    balance: data.paise,
                                    on_simulate: move |paise| -> SimulationFuture {
                                        let service = service.clone();
                                        Box::pin(async move { service.simulate(paise).await })
                                    },
                                    on_busy: move |value| busy.set(value),
                                    on_recorded: move |_| account.restart(),
                                    on_view_activity: move |reference| show(Tab::Activity, Some(reference))
                                }
                            },
                            Tab::Profile => rsx! {},
                        },
                        Some(Err(error)) if !account.pending() => rsx! {
                            StateMessage { title: "Demo data unavailable", message: error.message() }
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
                        // `disabled` is a boolean attribute in every Dioxus renderer; `inert` is not.
                        disabled: navigation_blocked,
                        "aria-current": if item == active { "page" } else { "false" },
                        onclick: move |_| navigate(item),
                        span { "aria-hidden": "true", "{item.icon()}" }
                        "{item.label()}"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::dioxus_core::Mutation;
    use service::{Account, PreviewProfile, Recipient, ServiceError, Transaction};

    #[derive(Clone)]
    struct AlternatePreview {
        offline: bool,
    }

    impl PreviewService for AlternatePreview {
        async fn account(&self) -> Result<Account, ServiceError> {
            if self.offline {
                return Err(ServiceError::new("Alternate preview is offline."));
            }
            Ok(Account {
                reference: String::from("TEST-42"),
                paise: 42_100,
                transactions: Vec::new(),
            })
        }

        fn profile(&self) -> PreviewProfile {
            PreviewProfile {
                name: String::from("Leena Rao"),
                initials: String::from("LR"),
            }
        }

        fn recipient(&self) -> Recipient {
            Recipient {
                name: String::from("Alternate Demo"),
                reference: String::from("TEST-QR"),
            }
        }

        async fn simulate(&self, _paise: u64) -> Result<Transaction, ServiceError> {
            Err(ServiceError::new(
                "Alternate preview does not simulate payments.",
            ))
        }
    }

    fn rendered_text(app: fn() -> Element) -> Vec<String> {
        let mut dom = VirtualDom::new(app);
        let mut initial = dom.rebuild_to_vec();
        initial.edits.extend(dom.render_immediate_to_vec().edits);
        initial
            .edits
            .into_iter()
            .filter_map(|edit| match edit {
                Mutation::CreateTextNode { value, .. } | Mutation::SetText { value, .. } => {
                    Some(value)
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn alternate_service_supplies_home_data() {
        let rendered = rendered_text(|| preview(AlternatePreview { offline: false }));
        assert!(rendered.iter().any(|value| value == "Hello, Leena."));
        assert!(rendered.iter().any(|value| value == "₹421.00"));
        assert!(rendered.iter().any(|value| value.contains("TEST-42")));
    }

    #[test]
    fn alternate_service_error_reaches_the_app() {
        let rendered = rendered_text(|| preview(AlternatePreview { offline: true }));
        assert!(
            rendered
                .iter()
                .any(|value| value == "Alternate preview is offline.")
        );
    }

    #[test]
    fn activity_without_transactions_explains_the_empty_history() {
        let rendered = rendered_text(|| {
            rsx! {
                Activity { transactions: Vec::new(), receipt_reference: None }
            }
        });
        assert!(rendered.iter().any(|value| value == "No transactions yet"));
    }

    #[test]
    fn activity_with_an_unmatched_reference_suggests_changing_the_search() {
        let rendered = rendered_text(|| {
            rsx! {
                Activity {
                    transactions: vec![Transaction {
                        id: "DEMO-1".into(),
                        name: "Example Demo".into(),
                        note: "Test fixture".into(),
                        paise: 100,
                        direction: service::Direction::Outgoing,
                    }],
                    receipt_reference: Some("DEMO-UNKNOWN".into()),
                }
            }
        });
        assert!(
            rendered
                .iter()
                .any(|value| value == "No matching transactions")
        );
    }
}
