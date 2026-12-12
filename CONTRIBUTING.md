# Contributing

Thanks for taking the time to help. This guide covers what the project accepts and how to get a change merged.

## Ground rules

- **Rust only.** All first-party application code, styling and tests are written in Rust. Styles live in [`src/theme.rs`](src/theme.rs) as an embedded string.
- **Simulated, always.** Every balance, transaction and receipt is fictional and must say so on screen. Changes that make a simulated action look real won't be merged.
- **Out of scope for now:** a backend, real payment rails, authentication and AI features.
- **Follow the design documents.** The [design tokens](docs/design/DESIGN_TOKENS.md), [design brief](docs/design/MOBILE_DESIGN_BRIEF.md) and [screen spec](docs/design/MOBILE_SCREEN_SPEC.md) describe the paper ledger look. New colour pairs need WCAG AA contrast in both light and dark.

## Workflow

1. Open an issue first, or comment on an existing one, so the change can be discussed before you write it.
2. Branch from `main` and keep the change focused on that issue.
3. Run the checks below until they pass.
4. Open a pull request that links the issue, for example `Closes #12`. Include screenshots for anything visible.

## Checks

These run on every pull request. Run them locally first:

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --features web --target wasm32-unknown-unknown
```

For interface changes, try the flow in the browser preview with `dx serve --web`, and on an Android emulator or iOS simulator if you can. The [README](README.md#run-on-a-phone) lists the setup for each platform.

## Licensing

By contributing, you agree that your contribution is dual licensed under the [MIT](LICENSE-MIT) and [Apache 2.0](LICENSE-APACHE) licenses, matching the rest of the project.
