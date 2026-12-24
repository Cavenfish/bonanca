# AGENTS.md

Bonança is an open-source Rust library for creating crypto DeFi bots on
various blockchains: HD wallets, `KeyVault` for key handling, trading,
lending and borrowing, oracles, and more.

In scope for agents: the Rust workspace at the repo root — `crates/*`
(keyvault, wallets, defi, oracle, api-lib, python) and
`examples/crates/*` (index-fund, grid-bot). The root package `bonanca`
re-exports `keyvault` and `wallets` (plus `defi`/`oracle` behind their
features). `docs/` is an mdBook that CI builds and deploys; update it when
behavior you touch is documented there.

## Rules

- Aim for the smallest complete change.
- Never make commits, and never push — leave the changes in the working
  tree.
- Everything public should get docstrings (Rustdoc on public items).
- Always update the docs when making edits to the code: if the change
  affects behavior documented in `docs/`, update the mdBook too.
- NEVER add an external dependency. If you can't finish your task without
  adding one, say so and ask if that dependency can be added.

### The smallest complete change

- Skip features, options and flexibility nobody asked for. A vague request ("build me X") gets the smallest version that does the core job.
- Use helper functions, components, patterns and objects in the codebase the way the surrounding code does.
- A one-liner that needs decoding is not short.

## Before declaring work done

From the repo root:

1. `cargo test` — workspace unit and integration tests (CI runs
   `cargo test --workspace --verbose`, so make sure the workspace passes).
2. `cargo clippy --all-targets` — lints are enforced; the workspace runs
   `all` and `pedantic` at warn level (see clippy.toml).
3. `cargo fmt` — format with rustfmt.toml (edition 2024, `max_width = 100`,
   imports grouped `Crate` with `StdExternalCrate` order). Run
   `cargo fmt --check` to verify without writing.

## Style and security notes

- Keep changes scoped to the task; don't reformat unrelated code.
- Don't commit secrets or `.env` files; examples must not rely on `.env` —
  go through the `KeyVault` APIs for key material.
