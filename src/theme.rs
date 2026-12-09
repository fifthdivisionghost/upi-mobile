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

pub const STYLES: &str = r#"
* { box-sizing: border-box; }
body { margin: 0; background: #101513; font: 1rem/1.5 system-ui, sans-serif; }
.shell {
  --canvas: #101513; --surface: #19211d; --text: #f0f7f2; --muted: #acbdb2;
  --accent: #a9f0c2; --ink: #14241a; --border: #34463c; --tint: #253d2e; --error: #ffb6ad;
  color-scheme: dark; color: var(--text); background: var(--canvas);
  height: 100vh; height: 100dvh; display: grid; grid-template-rows: auto minmax(0, 1fr) auto;
}
.shell.light {
  --canvas: #f1f5f1; --surface: #fff; --text: #18251d; --muted: #4d6356;
  --accent: #14653b; --ink: #fff; --border: #b7c9bd; --tint: #d8ebdd; --error: #942b20;
  color-scheme: light;
}
.top, nav {
  display: flex; align-items: center; justify-content: space-between; gap: 8px;
  padding-left: max(16px, calc((100% - 36rem) / 2 + 16px), env(safe-area-inset-left));
  padding-right: max(16px, calc((100% - 36rem) / 2 + 16px), env(safe-area-inset-right));
  background: var(--surface);
}
.top { padding-top: calc(12px + env(safe-area-inset-top)); padding-bottom: 12px; border-bottom: 1px solid var(--border); }
.brand { display: flex; align-items: center; gap: 8px; font-weight: 700; }
.brand-mark { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 10px; background: var(--accent); color: var(--ink); }
.badge { padding: 4px 8px; border-radius: 99px; background: var(--tint); color: var(--accent); font-size: .75rem; font-weight: 700; white-space: nowrap; }
main { width: 100%; max-width: 36rem; margin-inline: auto; overflow: auto; padding: 24px 16px; padding-left: max(16px, env(safe-area-inset-left)); padding-right: max(16px, env(safe-area-inset-right)); }
main > * + *, form > * + * { margin-top: 16px; }
h1, h2, p { margin: 0; }
h1 { font-size: clamp(1.8rem, 6vw, 2.5rem); letter-spacing: -.045em; line-height: 1.12; }
h2 { font-size: 1.125rem; letter-spacing: -.015em; }
section > h2 { margin-bottom: 8px; }
p, small { color: var(--muted); }
small { display: block; font-size: .8rem; }
.panel, .balance { border: 1px solid var(--border); border-radius: 20px; padding: 16px; background: var(--surface); }
.panel > * + * { margin-top: 12px; }
.review-dialog { position: static; width: 100%; margin-inline: 0; color: inherit; }
.balance {
  position: relative; isolation: isolate; overflow: hidden;
  background: radial-gradient(ellipse at top right, var(--tint), transparent 72%), var(--surface);
}
.balance::before {
  content: ""; position: absolute; z-index: -1; pointer-events: none;
  inset-block-start: -96px; inset-inline-end: -72px; width: 192px; height: 192px;
  border-radius: 50%; border: 1px solid var(--accent); opacity: .16;
  box-shadow: 0 0 0 16px var(--tint), 0 0 0 17px var(--accent), 0 0 0 32px var(--tint), 0 0 0 33px var(--accent);
}
.balance-label { display: block; color: var(--muted); font-size: .875rem; font-weight: 650; }
.balance-value {
  display: block; font-size: clamp(1.8rem, 9vw, 3.2rem); letter-spacing: -.055em;
  line-height: 1.12; margin-block: 8px 16px; overflow-wrap: anywhere;
}
.balance-account {
  display: flex; align-items: baseline; justify-content: space-between; flex-wrap: wrap; gap: 4px 12px;
  border-top: 1px solid var(--border); padding-top: 12px;
}
.balance-reference { color: var(--text); letter-spacing: .04em; font-variant-numeric: tabular-nums; }
.balance-value, .amount { font-variant-numeric: tabular-nums; }
.actions, .filters { display: flex; flex-wrap: wrap; gap: 8px; }
.actions > * { flex: 1 1 auto; }
.home-actions > .button { display: flex; justify-content: center; align-items: center; gap: 8px; min-height: 52px; padding-inline: 12px; }
.home-actions > .primary { flex-grow: 2; }
.action-icon { flex: none; line-height: 1; font-size: 1.125rem; }
.recent-activity { margin-top: 24px; }
.recent-activity > h2 { margin-bottom: 12px; }
button, input { font: inherit; }
button, summary, input[type="checkbox"] { cursor: pointer; }
button:disabled { cursor: default; opacity: .65; }
.button, .filters button { min-height: 44px; padding: 8px 16px; border: 1px solid var(--border); border-radius: 12px; color: var(--text); background: var(--surface); font-weight: 650; }
.primary { background: var(--accent); color: var(--ink); border-color: transparent; }
.filters { gap: 4px; padding: 4px; background: var(--canvas); border: 1px solid var(--border); border-radius: 16px; }
.filters button { flex: 1 1 auto; font-size: .875rem; padding-inline: 8px; background: transparent; border-color: transparent; }
.filters button[aria-pressed="true"] { background: var(--tint); border-color: var(--accent); color: var(--accent); }
:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
main:focus-visible { outline-offset: -2px; }
.field { display: grid; gap: 8px; font-size: .875rem; font-weight: 650; }
.field input { width: 100%; min-height: 48px; padding: 8px 12px; color: var(--text); background: var(--surface); border: 1px solid var(--border); border-radius: 12px; font-size: 1rem; }
.field input::placeholder { color: var(--muted); }
.transaction + .transaction, .info + .info { border-top: 1px solid var(--border); margin-top: 0; }
.transaction summary { display: flex; align-items: center; gap: 8px; min-height: 64px; padding-block: 8px; list-style: none; }
summary::-webkit-details-marker { display: none; }
.tile { display: grid; place-items: center; flex: 0 0 36px; width: 36px; height: 36px; border-radius: 12px; color: var(--accent); background: var(--tint); font-weight: 700; }
.row-label { flex: 1; min-width: 0; overflow-wrap: anywhere; line-height: 1.25; }
.row-label small { margin-top: 4px; }
.amount { white-space: nowrap; font-size: .875rem; }
.positive { color: var(--accent); }
.chevron { color: var(--muted); font-size: 1.2rem; }
details[open] .chevron { transform: rotate(90deg); }
.transaction-details {
  display: grid; grid-template-columns: auto minmax(0, 1fr); gap: 4px 12px; font-size: .875rem;
  margin: 0 0 12px; padding: 12px; background: var(--canvas); border-radius: 12px;
}
@media (max-width: 360px) {
  .transaction-details { grid-template-columns: minmax(0, 1fr); }
  .transaction-details dd + dt { margin-top: 8px; }
}
dt { color: var(--muted); }
dd { margin: 0; overflow-wrap: anywhere; }
nav { padding-top: 8px; padding-bottom: calc(8px + env(safe-area-inset-bottom)); border-top: 1px solid var(--border); }
nav button { flex: 1; display: grid; place-items: center; min-height: 52px; padding: 4px; border-radius: 12px; border: 0; background: transparent; color: var(--muted); font-size: .75rem; font-weight: 650; }
nav button span { font-size: 1.2rem; line-height: 1; }
nav button[aria-current="page"] { background: var(--tint); color: var(--accent); }
.state { display: grid; justify-items: start; gap: 8px; }
.spinner { width: 20px; height: 20px; border: 2px solid var(--border); border-top-color: var(--accent); border-radius: 50%; animation: spin .8s linear infinite; }
@keyframes spin { to { transform: rotate(360deg); } }
@media (prefers-reduced-motion: reduce) { .spinner { animation: none; } }
.viewfinder {
  position: relative; display: grid; place-items: center; min-height: 136px; border: 1px dashed var(--border);
  border-radius: 16px; background: radial-gradient(ellipse at center, var(--tint), transparent 72%), var(--canvas);
  color: var(--accent); font-size: 2.25rem;
}
.viewfinder::before, .viewfinder::after {
  content: ""; position: absolute; width: 24px; height: 24px; border: 0 solid var(--accent); opacity: .55;
}
.viewfinder::before { inset: 16px auto auto 16px; border-width: 2px 0 0 2px; border-top-left-radius: 8px; }
.viewfinder::after { inset: auto 16px 16px auto; border-width: 0 2px 2px 0; border-bottom-right-radius: 8px; }
.receipt-status h2 { display: flex; align-items: center; gap: 8px; margin-block: 8px 12px; }
.receipt-check {
  display: grid; place-items: center; flex: 0 0 32px; height: 32px; border-radius: 50%;
  color: var(--accent); background: var(--tint);
}
.receipt-summary { padding-bottom: 12px; margin-bottom: 12px; border-bottom: 1px solid var(--border); }
.receipt-summary strong { color: var(--text); font-variant-numeric: tabular-nums; }
.error { color: var(--error); }
.identity, .preference { display: flex; align-items: center; gap: 12px; }
.identity .tile {
  flex-basis: 48px; width: 48px; height: 48px; border-radius: 16px; border: 1px solid var(--border);
  font-size: 1.125rem;
}
.preference { justify-content: space-between; min-height: 48px; cursor: pointer; }
.preference input {
  appearance: none; width: 40px; height: 24px; flex: 0 0 40px; margin: 0;
  border: 1px solid var(--border); border-radius: 99px;
  background: radial-gradient(circle at 11px 50%, var(--muted) 0 6px, transparent 7px), var(--canvas);
}
.preference input:checked {
  border-color: var(--accent);
  background: radial-gradient(circle at calc(100% - 11px) 50%, var(--ink) 0 6px, transparent 7px), var(--accent);
}
@media (forced-colors: active) {
  .preference input { appearance: auto; }
}
.info summary { padding-block: 12px; min-height: 44px; font-weight: 650; }
.info p { padding-bottom: 12px; }
"#;
