---
title: Testing
weight: 20
---

Run these checks from the repository root:

```sh
./scripts/check
./scripts/check-msrv
```

The scripts run formatting, strict Clippy, tests against the registry framework, executable Markdown, warning-free rustdoc, guide validation and dependency audits. The MSRV script checks Rust 1.99 separately. No bundled framework is used.

Install `cargo-audit` with `cargo install cargo-audit --locked`. Advisory checks require network access to the RustSec database. CI runs stable checks on Linux, macOS and Windows, with separate MSRV and security audit jobs on Linux.

The default suite includes real SQLite queue execution through `queue:work`, alongside framework view, HTTP, storage, cache, and mail tests. CI has a Chromium job that renders an invoice from MiniJinja and checks PDF text through responses, storage, and queue execution. Other renderer tests remain opt-in. See the [README renderer test instructions](https://github.com/spatie/laravel-pdf-rust/blob/main/README.md#renderer-tests) for Chromium, WeasyPrint and PHP dependencies.
