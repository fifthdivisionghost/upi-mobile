# UPI Preview

A Rust and Dioxus mobile frontend for exploring a UPI payment flow with fictional data. Every transaction and balance is simulated. The app never moves money or connects to a bank. Demo history and preferences reset when the app closes.

Home shows the demo balance and recent activity. Activity supports search, direction filters, and transaction details. Scan uses a fictional QR recipient to walk through amount entry, review, and a simulated receipt. Profile includes appearance and notification preferences. Live camera scanning and device notifications are unavailable.

## Run the browser preview

Install [Rust with rustup](https://rustup.rs/) and [Dioxus CLI 0.7.10](https://github.com/DioxusLabs/dioxus/releases/tag/v0.7.10). The repository pins Rust 1.98.0.

```sh
rustc --version
rustup target add wasm32-unknown-unknown
dx serve --web
```

## Verify the code

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

## Native development

| Platform | Setup | Build |
| --- | --- | --- |
| Android arm64 | Rust target `aarch64-linux-android`, JDK 17, Android SDK Platform 35 and NDK 29. Set `JAVA_HOME`, `ANDROID_HOME`, and `ANDROID_NDK_HOME`. [Android SDK setup](https://developer.android.com/tools/sdkmanager) | `dx build --android --target aarch64-linux-android --locked` |
| iOS simulator on Apple silicon | Rust target `aarch64-apple-ios-sim`, full Xcode, and an iOS simulator runtime. [Xcode setup](https://developer.apple.com/documentation/safari-developer-tools/installing-xcode-and-simulators) | `dx build --ios --target aarch64-apple-ios-sim --locked` |

Use `dx serve --android` with the emulator running. The Android arm64 debug APK passed the demo flow on an Android 15 emulator, and TalkBack identified the Activity filters and Profile preferences. The baseline iOS bundle builds, but iOS 27 requires UIKit scene lifecycle support to open it. The separate iOS compatibility build passed the simulator demo flow and has an Android regression under investigation. [Project status](PROJECT_STATUS.md) · [iOS compatibility PR](https://github.com/fifthdivisionghost/upi-mobile/pull/22)

The [screen spec](docs/design/MOBILE_SCREEN_SPEC.md) describes the app flow. Follow the [project context](PROJECT_CONTEXT.md) for the issue and pull request workflow.
