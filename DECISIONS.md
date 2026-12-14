# Decisions

- Dioxus 0.7 with Rust RSX and a shared WebView UI is the provisional choice. Keep platform readiness pending until both device builds pass. See the [Dioxus mobile guide](https://dioxuslabs.com/learn/0.7/guides/platforms/mobile/).
- Use in-memory state and a replaceable async service contract. The app supplies owned display data and a simulation callback to the screens. Keep amounts in integer paise.
- Keep styling embedded in Rust. Use system typography and no remote fonts or images.
- UPI Preview is a working label. Ideas to validate with users include clearer payment review and more useful spending history.
- The project aims to become a real UPI app (December 2026). It must operate as a third-party application provider through a sponsor PSP bank with NPCI approval, so the owner needs an Indian company and a bank partnership before real payments. Until then, all payments are simulated or run in the bank's test environment. See ROADMAP.md.
- The backend is written in Rust, and payment data is hosted only in India.
- Open: the NPCI Common Library and the SIM and SMS APIs are native Android and iOS components. Allowing thin Kotlin and Swift bridge layers for them would be the only exception to the Rust-only rule. Decide before milestone 17.
- Open: which PSP bank to partner with. Confirm current NPCI and bank requirements with that bank before milestone 18.
- The app never shows its own UPI PIN entry. Real PIN entry uses NPCI's Common Library screen. In the sandbox, the PIN step is a Confirm (demo) button with no number pad, so the demo never teaches people to type a PIN into an unofficial screen.
- A payment whose result is unknown is shown as Pending and checked automatically, never retried by the app. Every payment request carries a unique key so the backend can reject repeats.
- Home's always-visible balance gives way to Check balance, because a real UPI balance needs the PIN each time.
- The app does not send or receive payment requests between people, only from merchants, following NPCI's end of those requests (to confirm with the partner bank).
- Camera access is unavailable in this build. Provide an explicit fictional QR recipient to exercise the rest of the flow.
