# Roadmap

The goal is a real UPI app that people in India can use to pay with their own bank accounts. An app connects to UPI only as a third-party application provider (TPAP): an Indian company that works with a partner bank (the payment service provider, or PSP) and is approved by NPCI. Until that approval and the bank's certification are in place, every transaction stays simulated or runs in the bank's test environment, and the app keeps the Demo mode label.

The work runs on two tracks. **Build** milestones can start now and are tested against a sandbox. **Gates** are business and regulatory steps the project owner has to complete. The build milestones after each gate cannot start until it is cleared.

## Done

0. Inspect the repository and tools.
1. Bootstrap the Rust project.
2. Establish design tokens and screen specs.
3. Build the shell and navigation.
4. Build Home.
5. Build Activity and transaction details.
6. Build the simulated Scan & Pay flow.
7. Build Profile and settings.
8. Integrate the local mock service.
9. Polish layouts and responsive behavior.
10. Verify on Android and iOS.

## Build: works against a sandbox

11. **Stabilize the mobile frontend.** Finish the VoiceOver check on a physical iPhone (issue #26).
12. **Specify the real product.** Extend the screen spec with the flows a UPI app needs: onboarding, linking a bank account, the user's UPI ID, paying a UPI ID, phone number or QR code, collect requests and approving them, setting and changing the UPI PIN, checking the balance, transaction status (pending, success, failed, deemed approved), raising a complaint, and blocking a payee. Each flow gets its error and timeout states. Mandates and UPI Lite come later.
13. **Real QR codes and payment links.** Parse `upi://pay` links and UPI QR codes in Rust, validate them, and fill in the payee and amount. Add camera scanning on Android and iOS. Payments themselves stay simulated.
14. **Rust backend foundation.** Build an API server in Rust that the app's `PreviewService` contract calls in place of `MockService`. It needs accounts and devices, a transaction state machine, idempotent payment requests, an audit log, and reconciliation of transactions whose final status is not yet known. Its first payment connector is a sandbox that behaves like a PSP bank, including slow and failed responses. Payment data is hosted only in India.
15. **Onboarding and device binding.** Verify the phone number by sending an SMS from the SIM in the device, as UPI requires. Bind the app to that device and SIM, add an app lock with biometrics or a device passcode, and handle SIM changes, reinstalls and a lost phone. Runs against the sandbox.
16. **Security and privacy foundation.** Write a threat model. Keep secrets in the Android Keystore and the iOS Keychain, pin the API certificates, detect rooted or jailbroken devices, keep personal data out of logs, and publish a privacy policy that meets the Digital Personal Data Protection Act, 2023. Add a grievance contact inside the app.
17. **Native bridge.** Write the thin Android and iOS layers that the NPCI Common Library (the secure UPI PIN entry screen) and the SIM and SMS APIs need. These platform APIs cannot be called from Rust alone, so this milestone needs an exception to the Rust-only rule (see DECISIONS.md).

## Gate A: company and partner bank

- Register a company in India to operate the app.
- Sign an agreement with at least one sponsor PSP bank, which provides the UPI handle (for example `@bank`) and its test environment.
- Apply to NPCI through that bank for TPAP approval.

## Build: with a partner bank

18. **Partner integration.** Connect the backend to the PSP bank's UPI APIs in its test environment, and add the NPCI Common Library through the native bridge. Replace the sandbox connector, keeping it for automated tests.
19. **Certification and audit.** Pass the bank's and NPCI's test cases, a security audit by a CERT-In empanelled auditor, and the bank's compliance review. Fix every finding before launch.

## Gate B: approval to go live

- NPCI and the partner bank approve the app for real payments.
- Remove the Demo mode label only after this approval.

## Launch

20. **Pilot.** Release to a small group with real money and low limits. Monitor payment success rates, response times and complaints, and handle disputes through the bank's process.
21. **General availability.** Publish on the Play Store and the App Store, and add the features deferred from milestone 12.

Web, macOS and Windows are no longer planned: UPI binds an account to a phone's SIM, so the app is mobile only.
