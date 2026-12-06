# Decisions

- Dioxus 0.7 with Rust RSX and a shared WebView UI is the provisional choice. Keep platform readiness pending until both device builds pass. See the [Dioxus mobile guide](https://dioxuslabs.com/learn/0.7/guides/platforms/mobile/).
- Use in-memory state and a replaceable async service contract. The app supplies owned display data and a simulation callback to the screens. Keep amounts in integer paise.
- Keep styling embedded in Rust. Use system typography and no remote fonts or images.
- UPI Preview is a working label. Ideas to validate with users include clearer payment review and more useful spending history.
- Camera access is unavailable in this build. Provide an explicit fictional QR recipient to exercise the rest of the flow.
