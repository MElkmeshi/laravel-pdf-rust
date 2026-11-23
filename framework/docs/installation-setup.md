---
title: Installation & setup
weight: 2
---

Use Rust stable with rustfmt and Clippy. The minimum supported compiler is 1.89. The workspace uses edition 2024. Bundled SQLite needs a C compiler; no PHP, Node, external database, or credentials are needed.

From the `framework` directory:

```sh
cargo install --locked cargo-audit --version 0.23.0
cargo build --locked --workspace
./scripts/check
cargo run --locked --bin standin-artisan -- health:check
```

This is unpublished code. In another local package, add `spatie-laravel-contracts` as a path dependency pointing to `crates/contracts`. Add `spatie-laravel-standin` only to the test application or development dependencies. Do not add the stand-in to package domain code.

The lockfile records the tested dependency graph. The `rust-toolchain.toml` file installs rustfmt and Clippy when rustup selects the toolchain. Install MSRV separately with `rustup toolchain install 1.89.0 --profile minimal` when testing it.

The check script runs `cargo audit` against RustSec advisories. It requires network access to update the advisory database and fails if the audit tool is missing or the audit fails.

On an orb with a C compiler, run `./.agents/setup` to install a missing Rust toolchain, install `cargo-audit`, and fetch locked dependencies. It can be rerun. Like the workflow template, this nested setup script is not automatically active for the parent PHP repository.

The [workflow template](../.github/workflows/quality.yml) can run Linux, Windows, macOS, and MSRV checks if this directory later becomes a repository. It does not run from its current nested location. Do not relocate or publish it without approval.
