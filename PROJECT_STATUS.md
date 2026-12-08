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
- Android accessibility inspection confirmed settings labels and checked states in the WebView tree. TalkBack hardware swipes and double-taps navigated from Home through the ₹12.50 simulation and into Activity, reaching its matching demo reference. Spoken announcements still need a listening check.
- At 320 dp and 150% Android font scale, all four tabs remained usable. The Activity search hint fit, transaction labels and values stacked without splitting words, and scrolling kept the Scan action reachable above the navigation.
- iOS: The arm64 build from `dx build --ios --target aarch64-apple-ios-sim --locked` installed on an iPhone 17 simulator with iOS 27.2. At launch, UIKit terminated the app before Home appeared. The crash report shows `EXC_BREAKPOINT (SIGTRAP)` in `UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption`. See the [iOS 27 SDK requirement](https://developer.apple.com/documentation/uikit/transitioning-to-the-uikit-scene-based-life-cycle) and [startup issue #21](https://github.com/fifthdivisionghost/upi-mobile/issues/21).
- Milestone 11: complete the iOS smoke test, the Android spoken-feedback check, and the iOS screen reader check.
- Camera permissions and live scans are unavailable. Scan has an explicit demo QR workflow. Settings and payment history reset on restart.

## Next exact action

1. In an isolated checkout, test [Dioxus 0.8.0-alpha.4](https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.4) with the UIKit scene configuration supported by its Tao dependency. Build with the iOS 27.2 SDK, install with `xcrun simctl install`, and confirm Home stays visible before proposing a dependency update. Track results in [issue #21](https://github.com/fifthdivisionghost/upi-mobile/issues/21) and follow the [upstream Dioxus issue](https://github.com/DioxusLabs/dioxus/issues/5853).
2. On iOS, verify safe areas and all four tabs. Submit an invalid amount, then simulate ₹12.50 with the demo recipient. Confirm no camera prompt, a simulated receipt, a matching Activity result by reference, and a ₹12.50 reduction in the Home demo balance. Check the theme toggle and keyboard layout.
3. Listen to the Android TalkBack announcements during the demo flow. Verify iOS accessibility with Accessibility Inspector and repeat the screen reader flow with VoiceOver on a supported iPhone.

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
