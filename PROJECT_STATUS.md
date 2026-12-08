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
- Android: `dx build --android --target aarch64-linux-android --locked` succeeded locally with SDK 35, NDK 29, and JDK 17. Android build tools verified the debug APK signature and arm64 library. The APK installed and ran on a Pixel 6 API 35 arm64 emulator.
- Android smoke test passed for all four tabs, rejecting an empty amount, entering ₹12.50 with the Android keyboard, and opening receipt DEMO-105 in Activity. The matching row was labeled simulated and Home changed from ₹24,850.60 to ₹24,838.10. The demo balance reset on app restart. Incoming filtering, empty search, and both preferences worked. The app requested no camera permission. The navigation fit inside the screen with and without the keyboard.
- Android accessibility inspection confirmed the settings' labels and checked states in the WebView accessibility tree. An interactive TalkBack pass is still pending.
- At 320 dp and 150% Android font scale, all four tabs remained usable. The shortened Activity search hint fit, and scrolling kept the Scan action reachable above the navigation. TalkBack started and showed a focus indicator, but the full gesture and spoken-feedback check remains open.
- iOS: Xcode 27.2 is installed. Its first-launch license agreement is open, and the command-line check reports that the agreement has yet to be accepted. The simulator runtime and native build are still pending.
- Milestone 11: complete the iOS smoke test and interactive screen reader checks.
- Camera permissions and live scans are unavailable. Scan has an explicit demo QR workflow. Settings and payment history reset on restart.

## Next exact action

1. Review the Xcode and Apple SDKs Agreement in the open Xcode window. If you agree, complete first launch and any administrator prompts. Install an [iOS Simulator runtime](https://developer.apple.com/documentation/safari-developer-tools/installing-xcode-and-simulators). Use full Xcode as the developer directory, confirm `xcrun --sdk iphonesimulator --show-sdk-path`, then run `dx build --ios` and `dx serve --ios` with the simulator running.
2. On iOS, verify safe areas and all four tabs. Submit an invalid amount, then simulate ₹12.50 with the demo recipient. Confirm no camera prompt, a simulated receipt, a matching Activity result by reference, and a ₹12.50 reduction in the Home demo balance. Check the theme toggle and keyboard layout.
3. Repeat the navigation and payment flow with TalkBack on Android and VoiceOver on iOS.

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

**Native build validation** is active on GitHub as an alternate build path. Confirm included Actions usage or a spending cap before using the hosted macOS runner. The workflow verifies packaging. Run interactive checks separately.
