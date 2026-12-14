# Project status

## Completed

Milestones 0–9: scaffolded the Rust project and design system, then implemented the shell, Home, Activity, Scan & pay, Profile, shared components and in-memory services. Payment simulation updates the demo balance and Activity in the same session. The design uses safe-area padding, responsive sizing and reduced-motion styling.

The mobile UI polish pass covers all four tabs, both themes, narrow layouts, and Android TalkBack feedback. [PR #25](https://github.com/fifthdivisionghost/upi-mobile/pull/25)

Milestone 10: packaged, installed, and exercised the native demo on Android 15 and iOS 27.2. Both builds validated the ₹12.50 simulation, opened receipt DEMO-105 in Activity, and updated the Home demo balance to ₹24,838.10. [PR #22](https://github.com/fifthdivisionghost/upi-mobile/pull/22)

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

The checks above passed on this Mac. Twelve Rust tests cover paise handling, rejected payments, local balance updates and sequential demo references, alternate service data and errors, the two Activity empty states, and the Scan & pay steps: a completed simulation, invalid and over-balance amounts, a repeated Simulate press, a rejected simulation, and a late result. The macOS mobile-feature check emits a future compatibility warning from transitive crate `block 0.1.6`.

The **Rust checks** workflow runs formatting, `cargo check`, tests, Clippy, and the web build on every pull request and push to `main`. It also checks and lints the iOS package against Dioxus 0.8.0-alpha.4 without native features. The mobile-feature builds still need the Native build validation workflow or a local SDK setup. A second job runs `cargo deny check advisories` with cargo-deny 0.22.3 for both packages. Each package's `deny.toml` checks all features, so the native and web dependencies are included.

`dx build --web --locked` also passed. A browser smoke test covered all four tabs, invalid amount feedback, the review dialog and receipt, transaction search, filters and details, the updated Home balance and the theme preference. At 390 × 844 CSS pixels, Home had no horizontal overflow and the bottom navigation stayed within the viewport.

The keyboard pass verified focus after tab changes and at the recipient, review, and receipt steps. The browser preview had one viewport declaration and no horizontal overflow at 320 × 568. Native zoom and safe areas still need emulator verification.

The receipt shortcut was checked in the browser with a ₹12.50 simulation. Activity showed the exact demo reference as a single expanded result, and clearing the search restored the complete list.

## Milestone 11 stabilization

The Scan & pay steps now live in a `ScanFlow` state machine in `src/screens/scan.rs`, separate from rendering, with unit tests for each transition. Services return an owned `ServiceError`, so a replacement service can report its own messages. The mock service issues demo references from a counter. The bottom navigation is disabled while a simulation is in progress, so leaving Scan cannot drop its result. Changing tabs and opening a receipt in Activity now happen in one step. Dependabot checks both Cargo lockfiles and the GitHub Actions weekly.

On the iPhone 17 simulator with iOS 27.2, the tab navigation, the empty-amount error, the ₹12.50 simulation, receipt DEMO-105 opening expanded in Activity, and the Home balance of ₹24,838.10 all passed. The mock service resolves immediately, so the disabled navigation during a simulation was checked in code and was not observed on screen. Do not use `inert` in RSX: Dioxus does not treat it as a boolean attribute, so `inert: false` renders `inert="false"` and disables the element.

Dependency advisories: cargo-deny found three `serde_json` 1.0.154 advisories (RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659) and a yanked `serde` 1.0.229 in both lockfiles. Both lockfiles now use `serde_json` 1.0.157 and `serde` 1.0.230, and both packages pass the advisory check.

Dioxus 0.7.11 and 0.7.12 are CLI-only releases; the library remains 0.7.10 on crates.io. CLI 0.7.12 built the Android app but reported an error on every build because its version did not match the library's. Keep CLI 0.7.10 with library 0.7.10.

On an Android 15 Pixel 6 emulator (`upi_pixel6_api35`), the tab navigation, the empty-amount error, the ₹12.50 simulation, receipt DEMO-105 opening expanded in Activity, the Home balance of ₹24,838.10, Edit amount keeping 12.50, and Start another simulation clearing the amount all passed. The emulator build used CLI 0.7.12 with library 0.7.10.

Fast input injected by `adb shell input text` sometimes dropped characters from the bound amount field (3 of 7 runs, all on the first launch after install). The amount field now uses `initial_value` instead of a bound `value`, so a render can't overwrite typing. After the change, 5 of 5 runs kept 12.50 on Android, and Edit amount still restores the amount on Android and iOS.

On the iPhone 17 simulator, the amount field twice failed to focus after the app was relaunched over a running copy. Clean installs of both the old and new builds focused on the first tap, so this looks like a simulator quirk rather than an app bug.

The Activity direction filter was reviewed and left unchanged. With a receipt selected, Incoming correctly shows no matches and offers Clear search.

## Paper ledger redesign

The interface now follows the paper ledger direction in `docs/design/MOBILE_DESIGN_BRIEF.md`: light by default with a working dark preference, ink text on warm paper, one vermilion accent kept for each screen's main action, serif figures for money, and dashed receipt rules. The decorative balance rings, glows and gradients and the improvised arrow logo are gone, and the product name is set as text. The review step and the receipt now lead with the amount. Text inputs no longer inherit the label's bold weight, and the Profile information rows use the same chevron as transaction rows. Design work follows the antislop rules (`miqdadbadjuber/anti-slop` 4.1.0, installed as user-level skills).

Every text pairing in both themes passed the antislop contrast checker at 5.2:1 or better, and control edges at 3.4:1 or better. On the iPhone 17 simulator: Home, the camera-unavailable state, the empty-amount error, the ₹12.50 review and receipt DEMO-105, the receipt opening in Activity with its details, the Profile toggles and information rows, and dark mode on Profile and Home (balance ₹24,838.10) all rendered and worked. On the Android 15 emulator: Home, the camera state, the amount step, the ₹12.50 review and receipt, Profile, and dark Home with the updated balance. Android uses Noto Serif for the serif figures and iOS uses New York.

## Accessibility audit (issue #26, first pass)

An audit of the shared interface in the web preview found four places where focus was lost or a change went unannounced, plus one control announced with the wrong role. All five are fixed:
- Back to scan and Start another simulation now move focus to the Camera unavailable heading. Previously the button that had focus disappeared and focus fell to the page body.
- Clear search returns focus to the search field.
- Escape on the review step returns to the amount step and keeps the entered amount. The open dialog is non-modal, so the browser had not handled the key.
- Activity has a visually hidden status that announces how many transactions remain after a search or filter. It stays silent when the empty state, which announces itself, is shown.
- The Profile toggles are exposed as switches, matching how they look.

In the browser each of these was confirmed by where focus landed, the live status text and the element roles. On the iPhone 17 simulator, Back to scan, Activity and the switches rendered and worked without layout changes. VoiceOver speech has not been checked: the simulator has no VoiceOver, and a physical iPhone is still needed. Format, check, 14 tests, Clippy for both packages and the web build passed.

## Public repository presentation

The README now opens with iPhone 17 simulator screenshots (Home, the ₹450.00 review, receipt DEMO-105, Activity and dark Home in `docs/screenshots`, taken from the main build), a feature list, the design summary, an architecture outline and the CI checks. The project is dual licensed under MIT or Apache-2.0, with `LICENSE-MIT`, `LICENSE-APACHE` and the `license` field in both Cargo manifests. `CONTRIBUTING.md`, `SECURITY.md`, issue forms for bugs and feature ideas, and a pull request template are added. Format, check, 12 tests, Clippy, the iOS package check and YAML parsing passed. Private vulnerability reporting, which `SECURITY.md` points to, is enabled. The repository description and topics (rust, dioxus, upi, android, ios, mobile-app, cross-platform) are set. The Rust checks workflow now cancels only superseded pull request runs, so two quick merges no longer leave a cancelled run on main that shows the badge as failing.

## Mobile visual polish

Home uses a distinct balance card, a separated demo account reference, and a stronger Scan action. Activity groups search and filters and separates expanded transaction details. Scan gives the fictional receipt a clearer amount and confirmation, and Profile uses visible toggles with native checkbox semantics.

Formatting, Rust checks, all six tests, Clippy, and the Android and web builds passed with Dioxus 0.7.10. On Android 15, the four tabs, Activity filters and empty search, theme switch, and ₹12.50 demo flow passed. At 320 dp and 150% font scale, both Home shortcuts, the Activity search hint, and the expanded transaction details stayed readable. The iPhone 17 simulator rendered the polished Home and Activity screens using the separate iOS 27 compatibility build, including the incoming filter and expanded details.

On Android 15, TalkBack's speech captions identified both Profile preferences and showed their checked and unchecked states. Hardware touch exploration and double-taps activated Activity filters. Captions showed the selected state, and Incoming and Outgoing returned only their matching simulated transactions. The emulator ran without audio output, so this check used the text sent to speech synthesis. [UI polish issue #24](https://github.com/fifthdivisionghost/upi-mobile/issues/24)

## Milestone 13: UPI payment links (first part)

`src/upi.rs` reads `upi://pay` links, the format inside UPI QR codes. It takes the payee's UPI ID (`pa`), name (`pn`), amount (`am`), currency (`cu`) and note (`tn`), and ignores fields meant for the bank. It refuses a link with no or an invalid UPI ID, an invalid amount, a currency other than rupees, damaged percent-encoding, control characters, overlong text, or any field repeated, since a repeated payee could show one person and pay another.

Scan has a "Paste a UPI payment link" field under the demo recipient. A valid link opens the amount step with the link's UPI ID, name and note. An amount set by the link is shown and can't be changed, and choosing a new payee always clears the amount. The name is labelled as coming from the link and not checked with a bank. The service's `simulate` now takes a `Payment` (recipient, amount, note), so the receipt and Activity record the link's payee and note. Payments are still simulated.

Format, check, 26 tests (12 new), Clippy, the mobile-feature check, the web build, and the iOS package check and Clippy as CI runs them all passed. `cargo clippy --all-targets` on the iOS package fails to build the tests, because they use the Dioxus 0.7 `dioxus_core` path; this was already the case and CI doesn't run it. In the web preview: a non-UPI link showed its reason and kept focus in the field, and a link for ₹180.00 to Juniper Coffee with the note "Table 4" went through review and the receipt (DEMO-105) and opened in Activity with that note. At 320 × 568 the Scan screen had no horizontal overflow. Not yet tried on Android or iOS.

Not done yet: camera scanning, and opening `upi://` links from other apps.

## Active and pending

- Android: `dx build --android --target aarch64-linux-android --locked` succeeded locally with SDK 35, NDK 29, and JDK 17. Android build tools verified the debug APK signature and arm64 library. The APK installed and ran on a Pixel 6 API 35 arm64 emulator.
- Android smoke test passed for all four tabs, rejecting an empty amount, entering ₹12.50 with the Android keyboard, and opening receipt DEMO-105 in Activity. The matching row was labeled simulated and Home changed from ₹24,850.60 to ₹24,838.10. The demo balance reset on app restart. Incoming filtering, empty search, and both preferences worked. The app requested no camera permission. The navigation fit inside the screen with and without the keyboard.
- Android accessibility inspection confirmed settings labels and checked states in the WebView tree. TalkBack hardware swipes and double-taps navigated from Home through the ₹12.50 simulation and into Activity, reaching its matching demo reference. Spoken announcements still need a listening check.
- At 320 dp and 150% Android font scale, all four tabs remained usable. The Activity search hint fit, transaction labels and values stacked without splitting words, and scrolling kept the Scan action reachable above the navigation.
- iOS: `platforms/ios` uses Dioxus 0.8.0-alpha.4 and a UIKit scene manifest. Android and web retain Dioxus 0.7.10 to avoid the prerelease renderer error. Both packages compile the shared Rust source. Cargo checked both the simulator and physical iPhone arm64 targets. Simulator installation and the complete demo flow passed on an iPhone 17 with iOS 27.2. Device signing and installation have yet to be tested. [VoiceOver issue #26](https://github.com/fifthdivisionghost/upi-mobile/issues/26)
- Milestone 11: finish iOS accessibility review and device verification.
- Camera permissions and live scans are unavailable. Scan has an explicit demo QR workflow. Settings and payment history reset on restart.

## Next exact action

1. Check the shared interface fixes with Accessibility Inspector on the simulator. Install a signed development build on a physical iPhone and repeat the demo flow with VoiceOver. [VoiceOver issue #26](https://github.com/fifthdivisionghost/upi-mobile/issues/26)
2. Revisit the separate iOS package once a Dioxus release supports UIKit scenes and Android mounted-event focus in the same version.
3. Milestone 12's first draft is in `docs/design/MOBILE_SCREEN_SPEC.md`: onboarding and device binding, bank linking, UPI PIN, UPI ID, Home with Check balance, Pay, payment status, merchant requests, Activity, complaints, blocking and Profile, each with its error and timeout states. Next: review the draft, check the items marked (confirm) with a partner bank once there is one, then turn the spec into screen designs and a service contract for milestone 14. In parallel, the owner can begin Gate A: registering a company and approaching sponsor PSP banks.
4. Milestone 13: try the pasted-link flow on Android and iOS. Then add camera scanning. A camera preview and a QR decoder need native camera access (Android CameraX or the WebView's camera permission, iOS AVFoundation), so first check whether the Dioxus WebView can grant camera access to `getUserMedia` on both platforms. If it can't, camera scanning waits for the native bridge decision in DECISIONS.md. Opening `upi://` links from other apps needs an Android intent filter and an iOS URL scheme.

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
