# Project status

## Completed

Milestones 0–9: scaffolded the Rust project and design system, then implemented the shell, Home, Activity, Scan & pay, Profile, shared components and in-memory services. Payment simulation updates the demo balance and Activity in the same session. The design uses safe-area padding, responsive sizing and reduced-motion styling.

## Checks

With Rust 1.98.0 and Dioxus 0.7.10:

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo check --locked --features mobile
cargo build --locked --features web --target wasm32-unknown-unknown
```

The checks above passed on this Mac. Six Rust tests cover paise handling, rejected payments, local balance updates, alternate service data and errors, and the two Activity empty states. The macOS mobile-feature check emits a future compatibility warning from transitive crate `block 0.1.6`.

`dx build --web --locked` also passed. A browser smoke test covered all four tabs, invalid amount feedback, the review dialog and receipt, transaction search, filters and details, the updated Home balance and the theme preference. At 390 × 844 CSS pixels, Home had no horizontal overflow and the bottom navigation stayed within the viewport.

The keyboard pass verified focus after tab changes and at the recipient, review, and receipt steps. The browser preview had one viewport declaration and no horizontal overflow at 320 × 568. Native zoom and safe areas still need emulator verification.

The receipt shortcut was checked in the browser with a ₹12.50 simulation. Activity showed the exact demo reference as a single expanded result, and clearing the search restored the complete list.

## Active and pending

- Milestone 10: Rust targets installed for Android arm64, iOS arm64 devices, and the iOS arm64 simulator.
- Android: Platform 35, Build Tools 35, NDK 29, platform tools, and JDK 17 are installed. `dx build --android --target aarch64-linux-android --locked` succeeded locally. Android build tools verified the debug APK signature and the arm64 native library. Emulator interaction is pending.
- iOS: `dx build --ios` and the simulator Cargo check reached compilation. Both stopped when `xcrun` could not locate the `iphonesimulator` SDK. Full Xcode and an iOS Simulator runtime are pending.
- Milestone 11: review layout, accessibility, navigation, and payment simulation on both platforms after the builds work.
- Camera permissions and live scans are unavailable. Scan has an explicit demo QR workflow. Settings and payment history reset on restart.

## Next exact action

1. Finish installing the API 35 arm64 emulator image, create and boot an arm64 virtual device, then install the built APK at `target/dx/upi-mobile/debug/android/app/app/build/outputs/apk/debug/app-debug.apk` with `adb -e install -r`. Run the smoke test below. [Android SDK setup](https://developer.android.com/tools/sdkmanager)
2. Install [full Xcode and an iOS Simulator runtime](https://developer.apple.com/documentation/safari-developer-tools/installing-xcode-and-simulators). Select full Xcode as the developer directory. Confirm `xcrun --sdk iphonesimulator --show-sdk-path`, then run `dx build --ios` and `dx serve --ios` with the simulator running.
3. On each platform, verify safe areas and all four tabs. Submit an invalid amount, then simulate ₹12.50 with the demo recipient. Confirm no camera prompt, a simulated receipt, a matching Activity result by reference, and a ₹12.50 reduction in the Home demo balance. Check the theme toggle and keyboard layout.

To reproduce the SDK setup and build on a new Apple silicon Mac, review and accept the applicable SDK licenses first.

```sh
export JAVA_HOME="$(/usr/libexec/java_home -v 17)"
export ANDROID_HOME="$HOME/Library/Android/sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"
"$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" --sdk_root="$ANDROID_HOME" --install \
  "platforms;android-35" "build-tools;35.0.0" "ndk;29.0.14206865" \
  "platform-tools" "emulator" "system-images;android-35;google_apis;arm64-v8a"
dx build --android --target aarch64-linux-android --locked
```

**Native build validation** is active on GitHub. Confirm included Actions usage or a spending cap before starting the Android job, then repeat for iOS. The workflow uses hosted macOS runner minutes. A passing build still leaves the interactive emulator checks above.
