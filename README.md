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

To try the demo, open **Scan → Use demo QR recipient**, enter **₹12.50**, and select **Review simulation → Simulate payment**. Then choose **View in Activity** to see the matching simulated transaction. From a fresh session, Home shows the demo balance drop from ₹24,850.60 to ₹24,838.10.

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
| iOS simulator on Apple silicon | Rust target `aarch64-apple-ios-sim`, full Xcode, an iOS simulator runtime, and [Dioxus CLI 0.8.0-alpha.4](https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.4). [Xcode setup](https://developer.apple.com/documentation/safari-developer-tools/installing-xcode-and-simulators) | Run `dx build --ios --target aarch64-apple-ios-sim --locked` from `platforms/ios`. |

Run Android and web commands from the repository root with Dioxus CLI 0.7.10. The package in `platforms/ios` uses the same Rust application with a separate dependency lockfile for the iOS 27 scene lifecycle. Use `dx serve --android` from the root with the Android emulator running, or `dx serve --ios` from `platforms/ios` with the iPhone simulator running.

The full simulated payment flow passed on Android 15 and iOS 27.2. Physical iPhone installation and VoiceOver verification are pending. [Project status](PROJECT_STATUS.md)

The [screen spec](docs/design/MOBILE_SCREEN_SPEC.md) describes the app flow. Follow the [project context](PROJECT_CONTEXT.md) for the issue and pull request workflow.
