// Dioxus injects its WebView loader just before the closing body tag.
#[cfg(feature = "mobile")]
pub const NATIVE_INDEX: &str = r#"<!doctype html>
<html lang="en-IN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <title>UPI Preview</title>
</head>
<body><div id="main"></div></body>
</html>"#;

// Paper ledger: warm paper, ink text, one vermilion accent kept for each screen's main action.
// Serif figures and dashed receipt rules are the identity motif. See docs/design/DESIGN_TOKENS.md.
pub const STYLES: &str = r#"
* { box-sizing: border-box; }
body { margin: 0; background: #f5efe3; font: 1rem/1.5 system-ui, sans-serif; }
body:has(.shell:not(.light)) { background: #16140f; }
.shell {
  --canvas: #16140f; --surface: #211d17; --text: #f2ecdf; --muted: #b9af9c;
  --accent: #f08a68; --ink: #1f1b14; --line: #857b69; --rule: #3d372d;
  --credit: #8fcda0; --error: #ffa48f; --press: #2c271f;
  --serif: ui-serif, "New York", "Noto Serif", Georgia, serif;
  color-scheme: dark; color: var(--text); background: var(--canvas);
  height: 100vh; height: 100dvh; display: grid; grid-template-rows: auto minmax(0, 1fr) auto;
}
.shell.light {
  --canvas: #f5efe3; --surface: #fffbf3; --text: #1f1b14; --muted: #5e5545;
  --accent: #b23a1e; --ink: #fffbf3; --line: #8a7f6c; --rule: #d6cbb6;
  --credit: #2b6a3c; --error: #9c2a14; --press: #ece3d2;
  color-scheme: light;
}
.top, nav {
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  padding-left: max(16px, calc((100% - 36rem) / 2 + 16px), env(safe-area-inset-left));
  padding-right: max(16px, calc((100% - 36rem) / 2 + 16px), env(safe-area-inset-right));
  background: var(--canvas);
}
.top { padding-top: calc(12px + env(safe-area-inset-top)); padding-bottom: 12px; border-bottom: 1px solid var(--rule); }
.brand { font-family: var(--serif); font-size: 1.125rem; font-weight: 700; letter-spacing: -.01em; }
/* A stamp, not a pill: it marks the real state of every screen (nothing here is a live payment). */
.badge {
  padding: 2px 8px; border: 1px dashed var(--line); border-radius: 3px;
  color: var(--text); font-size: .8125rem; font-weight: 650; white-space: nowrap;
}
main { width: 100%; max-width: 36rem; margin-inline: auto; overflow: auto; padding: 24px 16px 32px; padding-left: max(16px, env(safe-area-inset-left)); padding-right: max(16px, env(safe-area-inset-right)); }
main > * + *, form > * + * { margin-top: 16px; }
h1, h2, p { margin: 0; }
h1 { font-family: var(--serif); font-size: clamp(1.75rem, 7vw, 2.25rem); font-weight: 600; letter-spacing: -.02em; line-height: 1.15; }
h2 { font-size: 1.0625rem; letter-spacing: -.01em; }
section > h2 { margin-bottom: 8px; }
p, small { color: var(--muted); }
small { display: block; font-size: .8125rem; }
.panel { border: 1px solid var(--rule); border-radius: 10px; padding: 16px; background: var(--surface); }
.panel > * + * { margin-top: 12px; }
/* The only raised surface: the confirmation step sits above the flow it interrupts. */
.review-dialog {
  position: static; width: 100%; margin-inline: 0; color: inherit;
  border-color: var(--line); box-shadow: 0 8px 24px -12px rgb(0 0 0 / .35);
}
.balance { padding-block: 8px 4px; }
.balance-label { display: block; color: var(--muted); font-size: .875rem; font-weight: 650; }
.balance-value {
  display: block; font-family: var(--serif); font-size: clamp(2.4rem, 12vw, 3.5rem); font-weight: 600;
  letter-spacing: -.03em; line-height: 1.05; margin-block: 4px 16px; overflow-wrap: anywhere;
}
.balance-account {
  display: flex; align-items: baseline; justify-content: space-between; flex-wrap: wrap; gap: 4px 12px;
  border-top: 1px dashed var(--line); padding-top: 12px;
}
.balance-reference { color: var(--text); letter-spacing: .04em; font-variant-numeric: tabular-nums; }
.balance-value, .amount, .receipt-summary strong { font-variant-numeric: tabular-nums lining-nums; }
.actions, .filters { display: flex; flex-wrap: wrap; gap: 8px; }
.actions > * { flex: 1 1 auto; }
.home-actions { margin-top: 24px; }
.home-actions > .button { display: flex; justify-content: center; align-items: center; gap: 8px; min-height: 52px; padding-inline: 12px; }
.home-actions > .primary { flex-grow: 2; }
.action-icon { flex: none; line-height: 1; font-size: 1.125rem; }
.recent-activity { margin-top: 32px; }
.recent-activity > h2 { margin-bottom: 12px; }
button, input { font: inherit; }
button, summary, .preference, input[type="checkbox"] { cursor: pointer; }
button:disabled { cursor: not-allowed; opacity: .6; }
.button, .filters button {
  min-height: 44px; padding: 8px 16px; border: 1px solid var(--line); border-radius: 6px;
  color: var(--text); background: var(--surface); font-weight: 650;
}
.primary { background: var(--accent); color: var(--ink); border-color: var(--accent); }
@media (hover: hover) {
  .button:not(:disabled):hover, .filters button:hover { background: var(--press); }
  .primary:not(:disabled):hover { background: var(--accent); filter: brightness(1.08); }
  nav button:hover { color: var(--text); }
}
.button:not(:disabled):active, nav button:active { transform: translateY(1px); }
.filters { gap: 4px; padding: 4px; border: 1px solid var(--line); border-radius: 8px; background: var(--canvas); }
.filters button { flex: 1 1 auto; font-size: .875rem; padding-inline: 8px; background: transparent; border-color: transparent; border-radius: 5px; }
.filters button[aria-pressed="true"] { background: var(--text); color: var(--canvas); }
:focus-visible { outline: 2px solid var(--text); outline-offset: 2px; }
main:focus-visible { outline-offset: -2px; }
.visually-hidden { position: absolute; width: 1px; height: 1px; margin: -1px; padding: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; border: 0; }
.field { display: grid; gap: 8px; font-size: .875rem; font-weight: 650; }
.field input {
  width: 100%; min-height: 48px; padding: 8px 12px; color: var(--text); background: var(--surface);
  border: 1px solid var(--line); border-radius: 6px; font-size: 1rem; font-weight: 400;
}
.field input[inputmode="decimal"] { font-family: var(--serif); font-size: 1.375rem; font-variant-numeric: tabular-nums; }
.field input::placeholder { color: var(--muted); }
.field input[aria-invalid="true"] { border-color: var(--error); border-width: 2px; }
.transaction + .transaction, .info + .info { border-top: 1px dashed var(--rule); margin-top: 0; }
.transaction summary { display: flex; align-items: center; gap: 12px; min-height: 64px; padding-block: 8px; list-style: none; }
summary::-webkit-details-marker { display: none; }
.tile {
  display: grid; place-items: center; flex: 0 0 32px; width: 32px; height: 32px; border-radius: 6px;
  border: 1px solid var(--rule); color: var(--muted); font-weight: 700;
}
.row-label { flex: 1; min-width: 0; overflow-wrap: anywhere; line-height: 1.25; }
.row-label small { margin-top: 4px; }
.amount { white-space: nowrap; font-family: var(--serif); font-size: 1rem; font-weight: 600; }
.positive { color: var(--credit); }
.chevron { color: var(--muted); font-size: 1.2rem; }
details[open] .chevron { transform: rotate(90deg); }
.transaction-details {
  display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 4px 12px; font-size: .875rem;
  margin: 0 0 12px; padding: 12px; background: var(--canvas); border: 1px dashed var(--rule); border-radius: 6px;
}
@media (max-width: 360px) {
  .transaction-details { grid-template-columns: minmax(0, 1fr); }
  .transaction-details dd + dt { margin-top: 8px; }
}
dt { color: var(--muted); }
dd { margin: 0; overflow-wrap: anywhere; }
nav { padding-top: 4px; padding-bottom: calc(8px + env(safe-area-inset-bottom)); border-top: 1px solid var(--rule); }
nav button {
  flex: 1; display: grid; place-items: center; gap: 2px; min-height: 52px; padding: 4px;
  border: 0; border-top: 2px solid transparent; border-radius: 0; background: transparent;
  color: var(--muted); font-size: .75rem; font-weight: 650;
}
nav button span { font-size: 1.2rem; line-height: 1; }
/* The current tab is marked by weight, colour and a rule, so it reads without relying on colour alone. */
nav button[aria-current="page"] { border-top-color: var(--text); color: var(--text); font-weight: 750; }
.state { display: grid; justify-items: start; gap: 8px; }
.spinner { width: 20px; height: 20px; border: 2px solid var(--rule); border-top-color: var(--text); border-radius: 50%; animation: spin .8s linear infinite; }
@keyframes spin { to { transform: rotate(360deg); } }
@media (prefers-reduced-motion: reduce) {
  .spinner { animation: none; }
  .button:active, nav button:active { transform: none; }
}
.viewfinder {
  position: relative; display: grid; place-items: center; min-height: 148px;
  border: 1px dashed var(--line); border-radius: 8px; background: var(--canvas);
  color: var(--muted); font-size: 2.25rem;
}
.viewfinder::before, .viewfinder::after {
  content: ""; position: absolute; width: 24px; height: 24px; border: 0 solid var(--text);
}
.viewfinder::before { inset: 16px auto auto 16px; border-width: 2px 0 0 2px; }
.viewfinder::after { inset: auto 16px 16px auto; border-width: 0 2px 2px 0; }
.receipt-status h2 { display: flex; align-items: center; gap: 8px; margin-block: 8px 12px; }
.receipt-check {
  display: grid; place-items: center; flex: 0 0 28px; height: 28px; border-radius: 50%;
  color: var(--credit); border: 1.5px solid var(--credit);
}
.receipt-summary { padding-block: 12px; margin-bottom: 12px; border-block: 1px dashed var(--line); }
.receipt-summary strong { display: block; color: var(--text); font-family: var(--serif); font-size: 2rem; font-weight: 600; line-height: 1.15; }
.error { color: var(--error); font-weight: 600; }
.identity, .preference { display: flex; align-items: center; gap: 12px; }
.identity .tile { flex-basis: 48px; width: 48px; height: 48px; border-color: var(--line); color: var(--text); font-family: var(--serif); font-size: 1.125rem; }
.preference { justify-content: space-between; min-height: 48px; }
.preference input {
  appearance: none; width: 44px; height: 26px; flex: 0 0 44px; margin: 0;
  border: 1px solid var(--line); border-radius: 99px;
  background: radial-gradient(circle at 12px 50%, var(--line) 0 7px, transparent 8px), var(--canvas);
}
.preference input:checked {
  border-color: var(--text);
  background: radial-gradient(circle at calc(100% - 12px) 50%, var(--canvas) 0 7px, transparent 8px), var(--text);
}
@media (forced-colors: active) {
  .preference input { appearance: auto; }
}
.info summary {
  display: flex; align-items: center; justify-content: space-between; gap: 12px;
  padding-block: 12px; min-height: 44px; font-weight: 650; list-style: none;
}
.info summary::after { content: "›"; color: var(--muted); font-size: 1.2rem; font-weight: 400; }
.info[open] summary::after { transform: rotate(90deg); }
.info p { padding-bottom: 12px; }
"#;
