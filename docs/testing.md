---
title: Testing
weight: 20
---

Run these checks from the repository root:

```sh
./scripts/check
./scripts/check-msrv
```

The scripts check the package and bundled framework. They run formatting, strict Clippy, tests, executable Markdown, warning-free rustdoc, guide validation and dependency audits. The MSRV script checks Rust 1.89 separately.

Install `cargo-audit` with `cargo install cargo-audit --locked`. Advisory checks require network access to the RustSec database. CI runs stable checks on Linux, macOS and Windows, with separate MSRV and security audit jobs on Linux.

External renderer tests remain opt-in. See the [README renderer test instructions](https://github.com/spatie/laravel-pdf-rust/blob/main/README.md#renderer-tests) for Chromium, WeasyPrint and PHP dependencies and the verified integrations in [PARITY.md](https://github.com/spatie/laravel-pdf-rust/blob/main/PARITY.md).
