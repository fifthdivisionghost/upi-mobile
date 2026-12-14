# UPI Preview

[![Checks](https://github.com/fifthdivisionghost/upi-mobile/actions/workflows/checks.yml/badge.svg?branch=main)](https://github.com/fifthdivisionghost/upi-mobile/actions/workflows/checks.yml)
[![License: MIT or Apache-2.0](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue)](#license)
[![Rust 1.98](https://img.shields.io/badge/rust-1.98-orange)](rust-toolchain.toml)

A UPI payment app for Android and iOS, written entirely in Rust with [Dioxus](https://dioxuslabs.com). It walks through scanning a QR code, reviewing a payment and reading the receipt, all on fictional data. Nothing here moves money or talks to a bank.

<p align="center">
  <img src="docs/screenshots/home.jpg" width="190" alt="Home screen showing a demo balance of ₹24,850.60 and three recent transactions">
  <img src="docs/screenshots/review.jpg" width="190" alt="Review step showing ₹450.00 to Cedar Studio with a Simulate payment button">
  <img src="docs/screenshots/receipt.jpg" width="190" alt="Receipt DEMO-105 confirming a simulated ₹450.00 payment">
  <img src="docs/screenshots/activity.jpg" width="190" alt="Activity search for DEMO-105 with the transaction details expanded">
</p>

<p align="center"><sub>iOS 27 simulator, light appearance. Home, review, receipt and Activity.</sub></p>

## What's inside

- **Home** shows the demo balance and the latest transactions.
- **Scan & pay** uses a fictional QR recipient, then takes you through amount entry, a review step and a receipt.
- **Activity** has search, incoming and outgoing filters, and expandable transaction details.
- **Profile** switches between the light and dark appearance.
- **One Rust codebase** builds the Android app, the iOS app and a browser preview. Interface, logic and styling all live in [`src`](src).
- **Simulation is always visible.** A dashed "Demo mode" stamp stays in the header, and every amount, reference and receipt is labelled as simulated.

<img src="docs/screenshots/home-dark.jpg" width="190" align="right" alt="Home screen in the dark appearance after a ₹450.00 simulated payment">

## Design

The interface is styled as a paper ledger: warm paper, ink text, serif figures for money and dashed rules like a printed receipt. A single vermilion accent marks the main action on each screen. Dark mode keeps the same structure with inverted ink.

Every text and control colour pair passes WCAG AA contrast in both appearances. The tokens and the reasoning behind them are in [`docs/design`](docs/design).

<br clear="right">

## Try it in a browser

Install [Rust with rustup](https://rustup.rs/) and [Dioxus CLI 0.7.10](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10). The repository pins Rust 1.98.0.

```sh
rustup target add wasm32-unknown-unknown
dx serve --web
```

To walk the demo, open **Scan → Use demo QR recipient**, enter **₹12.50**, then choose **Review simulation → Simulate payment**. **View in Activity** opens the matching transaction. From a fresh session, Home shows the balance drop from ₹24,850.60 to ₹24,838.10. To try a payment link, paste one such as `upi://pay?pa=juniper@okbank&pn=Juniper%20Coffee&am=180.00&tn=Table%204` into **Paste a UPI payment link** and choose **Use link**. The payment is still simulated. Demo history and preferences reset when the app closes.

## Run on a phone

| Platform | Setup | Build |
| --- | --- | --- |
| Android arm64 | Rust target `aarch64-linux-android`, JDK 17, Android SDK Platform 35 and NDK 29. Set `JAVA_HOME`, `ANDROID_HOME` and `ANDROID_NDK_HOME`. [Android SDK setup](https://developer.android.com/tools/sdkmanager) | `dx build --android --target aarch64-linux-android --locked` |
| iOS simulator on Apple silicon | Rust target `aarch64-apple-ios-sim`, full Xcode, an iOS simulator runtime and [Dioxus CLI 0.8.0-alpha.4](https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.4). [Xcode setup](https://developer.apple.com/documentation/safari-developer-tools/installing-xcode-and-simulators) | Run `dx build --ios --target aarch64-apple-ios-sim --locked` from `platforms/ios`. |

Run Android and web commands from the repository root with Dioxus CLI 0.7.10. The package in `platforms/ios` uses the same Rust application with a separate dependency lockfile for the iOS 27 scene lifecycle. Use `dx serve --android` from the root with the Android emulator running, or `dx serve --ios` from `platforms/ios` with the iPhone simulator running.

The full simulated payment flow passes on Android 15 and iOS 27.2. Installation on a physical iPhone and a VoiceOver pass are still pending. See [project status](PROJECT_STATUS.md).

## How it's built

```text
src/
├── main.rs          app shell, navigation and shared state
├── service.rs       PreviewService trait and the in-memory MockService
├── components.rs    shared pieces such as transaction rows
├── theme.rs         the full stylesheet, embedded as a Rust string
└── screens/         home, activity, scan and profile
```

Screens never touch data directly. They call the async `PreviewService` trait, which `MockService` implements in memory, so a real backend could replace it without changing the interface. Money is stored as whole paise in a `u64`, which keeps rounding errors out of the arithmetic. The reasoning for these choices is in [DECISIONS.md](DECISIONS.md).

## Checks

Every pull request runs formatting, Clippy with warnings denied, the test suite, a WebAssembly build, an iOS package check and a dependency advisory scan with [cargo-deny](https://github.com/EmbarkStudios/cargo-deny). To run the same checks locally:

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

## Contributing

Issues and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first. The short version: keep everything in Rust, keep every transaction visibly simulated, and link your pull request to an issue. The [screen spec](docs/design/MOBILE_SCREEN_SPEC.md) and [roadmap](ROADMAP.md) show where the app is heading.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in this project, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
