# Mobile screen spec

This spec describes the flows the app needs to work as a real UPI app (roadmap milestone 12). Until the partner bank and NPCI approve the app (Gate B in ROADMAP.md), every flow runs against a service that simulates the bank and NPCI. The last section lists what the current build already does.

Details marked **(confirm)** come from general knowledge of UPI and have not been checked against current NPCI documents. Confirm them with the partner bank before milestone 18, because NPCI changes its rules often.

## Rules for every flow

- **Demo mode stays visible.** The dashed Demo mode stamp stays in the header, and every amount, reference and receipt is labelled as simulated until Gate B.
- **The app never handles the UPI PIN.** In the real app, PIN entry happens on NPCI's Common Library screen, which the app opens and gets an encrypted result from. In the sandbox, that step is a plain "Confirm (demo)" button with no number pad, so the demo never trains anyone to type a real PIN into an unofficial screen.
- **Show who gets the money.** Before any payment, show the payee's registered name as the bank reports it, plus their UPI ID. If the bank returns no name, say so plainly and let the user cancel.
- **Never pay twice by accident.** Every payment request carries a unique key that the backend uses to detect repeats. If the result is unknown, the payment shows as Pending and the app checks its status. It never offers "Try again" for a payment that may already have gone through.
- **Limits come from the service.** Per-payment and daily limits, and any lower limit for a new device or a recently reset PIN, are sent by the backend **(confirm)**. Errors name the specific limit that was hit.
- **Amounts are whole paise.** Amounts must be above zero with at most two decimal places, and are shown with Indian digit grouping (₹1,00,000.00).
- **Every screen that waits on the service handles:** loading, no network connection, a service error with Retry, and a timeout. A timeout during a payment leads to Pending (see Payment status), not to an error.
- **Accessibility carries over:** focus moves to the new heading when a step changes, status changes are announced, and nothing relies on colour alone.

## Navigation

The four tabs stay: Home, Activity, Scan, Profile. Onboarding runs before the tabs appear. Paying, checking the balance and the PIN flows open as full-screen steps over the tabs with a Back action, and the tab bar is disabled while money is moving.

## 1. Onboarding and device binding

UPI ties an account to a mobile number and to the SIM in the phone.

1. **Welcome.** What the app does, that it's in demo mode, and links to the terms and privacy policy. Main action: Get started.
2. **Choose the SIM.** On a phone with two SIMs, pick the one whose number is registered with the bank.
3. **Verify the number.** The app sends an SMS from that SIM to the bank's number **(confirm)**. On Android the app asks for SMS and phone permission first and explains why. On iOS the system message composer opens with the text filled in, and the user taps Send. The screen waits for the backend to confirm the SMS arrived.
4. **App lock.** Turn on biometric or device passcode lock. The user can skip this, and the app recommends turning it on.
5. Continue to Linking a bank account.

**States and errors:** permission denied (explain and offer to open Settings), no SIM or airplane mode, SMS not sent or not received in time (Retry, or change SIM), number already linked to another device (explain that continuing moves UPI to this phone), backend unreachable.

**Later events:** if the SIM is removed or changed, or the app is reinstalled, binding is cleared and onboarding starts again. Signing out on a lost phone is done through the bank's or the app's support process.

## 2. Linking a bank account

1. **Pick a bank:** search, with popular banks first.
2. **Fetch accounts:** the bank lists the accounts registered to the verified mobile number, showing the bank name, account type and last four digits only.
3. **Choose an account.** The first linked account becomes the primary account.
4. If the account has no UPI PIN yet, continue to Set UPI PIN. Otherwise linking is done.

**States and errors:** no accounts found for this number (explain that the number must match the one registered with the bank), bank's servers unavailable (Retry later), account already linked, bank not supported yet.

Profile lists linked accounts. The user can change the primary account or remove an account. Removing one asks for confirmation and does not affect the account at the bank.

## 3. UPI PIN

**Set or forgotten PIN.** Enter the last six digits of the debit card and its expiry date, or verify through Aadhaar OTP where the bank supports it **(confirm)**. The bank sends an OTP, and the new PIN (4 or 6 digits, set by the bank) is entered on the NPCI screen. Card details are collected and encrypted as the partner bank specifies and are never stored by the app.

**Change PIN.** Enter the old PIN and then the new PIN, both on the NPCI screen.

**States and errors:** wrong card details, OTP expired or wrong (Resend after a wait), too many attempts (locked out for a time set by the bank), card blocked or expired.

## 4. UPI ID

- The account gets a UPI ID on the partner bank's handle, for example `name@bank`. The user can choose another one if it's free. The app checks availability as they type.
- Profile shows the UPI ID with Copy and Share, and a QR code others can scan to pay the user.
- A UPI number (the user's mobile number or another number they choose) can map to the primary account **(confirm)**.

**States and errors:** ID taken (suggest alternatives), characters not allowed, could not save.

## 5. Home

- Greeting and the primary account (bank name and last four digits).
- **Check balance** in place of an always-visible balance. A real balance requires the UPI PIN each time, so Home shows it only after that check, and clears it when the user leaves the app.
- Main action: **Scan & pay**. Secondary actions: **Pay UPI ID or number**, and **My QR**.
- **Waiting for you:** merchant payment requests that need an answer (see Requests).
- Recent payees for quick repeat payments, and the latest transactions with a link to Activity.

## 6. Pay

Entry points: Scan (a QR code), Pay UPI ID or number, a recent payee, a `upi://pay` link opened from another app, or a request.

1. **Payee.** Scan the QR code, type a UPI ID, or type a mobile number. The app checks it with the bank and shows the payee's registered name and UPI ID. Merchants are labelled as such, and verified merchants say so.
2. **Amount and note.** If the QR code or link sets an amount, it is shown and can't be changed. Otherwise the user types one. An optional note can be added. The account to pay from is shown, with an option to change it.
3. **Review.** Amount first, then payee name, UPI ID, account and note. Main action: **Pay**. In the sandbox it reads **Pay (demo)**.
4. **PIN** on the NPCI screen. In the sandbox this is the Confirm (demo) button.
5. **Result:** Paid, Failed or Pending (see Payment status).

**States and errors:** QR code not a UPI code or damaged, UPI ID not found, payee blocked by the user, amount over a limit, not enough money (reported by the bank after the PIN, as UPI works), wrong PIN (with attempts remaining), bank or payee's bank unavailable, offline before paying (nothing was sent: safe to retry).

**Fraud warnings:** a first payment to a new payee above a set amount shows the payee name again with "Do you know this person?". A QR code that claims to *receive* money ("scan to get your refund") shows that scanning a code can only ever send money.

## 7. Payment status

A payment ends in one of:

- **Paid:** the receipt, with amount, payee name and UPI ID, account, date and time, note, and the UPI reference number (the 12-digit number banks and support ask for) **(confirm)**. Actions: Share receipt and View in Activity.
- **Failed:** the reason in plain words, and that no money left the account. If money left the account anyway, the reversal is automatic, and the screen says when to expect it **(confirm)**.
- **Pending:** the bank hasn't confirmed yet. Say that money may have left the account, that the payment will either complete or be refunded, and that the user must not pay again for the same thing. The app checks the status automatically and shows a notification when it changes. Pending payments show at the top of Activity.

## 8. Requests

- Merchants can send payment requests. NPCI has ended payment requests between people **(confirm)**, so the app neither sends nor receives requests from individuals.
- A request shows the merchant name, its UPI ID, the amount, the note and when it expires. The screen states that approving **sends** money. Actions: Pay (continues into Pay at step 3), Decline, and Block and report.
- Requests appear on Home under Waiting for you and as a notification. Expired requests disappear.

## 9. Check balance

Choose the account, if there is more than one, then enter the PIN on the NPCI screen. The balance shows with the time it was fetched, and stays until the user leaves the app or 60 seconds pass.

**States and errors:** wrong PIN, bank unavailable.

## 10. Activity

- Every payment, received money and request answered, newest first, with Pending at the top.
- Search by name, UPI ID, note or UPI reference number. Filter by Sent, Received, Pending and Failed, and by account.
- Opening a transaction shows all its receipt details and the actions: Share receipt, Pay again (sent payments only), Raise a complaint, and Block payee.
- History comes from the backend and survives restarts. The existing empty, no-match and error-with-Retry states stay.

## 11. Complaints

- Raise a complaint from a transaction, choosing a reason: money left my account but the payee didn't get it, payment failed but money was debited, paid the wrong person or amount, or I didn't make this payment.
- "I didn't make this payment" also tells the user to call their bank to block UPI, with a button to call the number shown.
- Each complaint gets a reference and a status: Received, With the bank, Resolved or Rejected, with the bank's reply. A complaints list lives in Profile.
- Show how to escalate if the complaint isn't resolved: to the bank, then NPCI, then the RBI Ombudsman **(confirm)**. Profile shows the app's grievance contact.

## 12. Blocking and reporting

- Block a UPI ID from a transaction, a request or the payee screen. Blocked IDs can't send the user requests, and paying them shows a warning.
- Report as fraud or spam when blocking, with an optional note.
- Profile lists blocked IDs, each with Unblock.

## 13. Profile and settings

- Name, mobile number, UPI ID and My QR.
- Linked accounts: primary account, add, remove.
- UPI PIN: change, forgot.
- Security: app lock, signed-in device, and Deregister UPI on this phone (asks for confirmation, then clears binding and returns to onboarding).
- Preferences: theme and notifications, saved on the device.
- Complaints, blocked IDs, help, privacy policy, terms and the grievance contact.

## Later

Not part of milestone 12: AutoPay mandates, UPI Lite, paying to a bank account number and IFSC, paying abroad, credit lines on UPI, Hindi and other Indian languages, and contacts integration.

## Built today

The current build is a demo of an earlier, smaller spec:

- Shell: UPI Preview and a persistent Demo mode label followed by the active screen. Bottom navigation: Home, Activity, Scan, Profile.
- Home: greeting, demo balance, account identifier, scan and history shortcuts, recent transactions.
- Activity: search by name or reference, filter all, incoming or outgoing, and inspect details. Handles loading, empty history, unmatched searches, and service errors with Retry.
- Scan: states camera and permission availability. Loads a fictional recipient, or reads a pasted `upi://pay` link (milestone 13), takes the amount unless the link fixes it, reviews it, and shows the simulation result. The receipt opens its exact simulated record in Activity.
- Profile: demo identity, theme, notification preference, privacy and security information, help. Preferences last for the session.
- Every transaction row and detail is marked simulated.

The always-visible demo balance on Home is replaced by Check balance (section 5) when the real flows are built.
