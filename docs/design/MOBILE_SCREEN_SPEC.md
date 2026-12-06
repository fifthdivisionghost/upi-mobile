# Mobile screen spec

- Shell: UPI Preview and a persistent Demo mode label followed by the active screen. Bottom navigation: Home, Activity, Scan, Profile.
- Home: greeting, demo balance, account identifier, scan and history shortcuts, recent transactions.
- Activity: search by name or reference, filter all/incoming/outgoing, inspect details. Handle loading, empty history, unmatched searches, and service errors with retry.
- Scan: state camera and permission availability. Load a fictional recipient, enter the amount, review, and display the simulation result. The receipt opens its exact simulated record in Activity.
- Profile: demo identity, theme, notification preference, privacy and security information, help. Preferences live for the session.
- Every transaction row and detail is marked simulated.
