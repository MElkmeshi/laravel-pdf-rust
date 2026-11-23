---
title: Installation & setup
weight: 4
---

This package is not published to crates.io. Clone the private repository and add a path dependency:

```toml
[dependencies]
spatie-pdf = { path = "../laravel-pdf-rust" }
```

## Installing the package

Run `./.agents/setup` from the repository root. It fetches the locked dependencies, installs the quality tools, and prepares Rust 1.89 for MSRV checks. The extended application contracts and test runtime are included under `framework/`; no sibling checkout or private dependency download is needed.

## Choosing a driver

Choose the driver that fits your application. See [requirements](requirements.md) for the software each driver needs.

### Browsershot driver (default)

Browsershot is the PHP package's default, not an implicit Rust dependency. Use `PhpBridgeDriver::new(PhpEngine::Browsershot, autoload)` to select it.

### Gotenberg driver

Use `GotenbergDriver::new(url)` with a running Gotenberg instance.

### Cloudflare driver

Use `CloudflareDriver::new(account_id, api_token)?`. Read credentials through your application's configuration, not from source code.

### WeasyPrint driver

Use `WeasyPrintDriver::default()`, or set its binary, arguments, and timeout explicitly.

### DOMPDF driver

Use `PhpBridgeDriver::new(PhpEngine::Dompdf, autoload)`. DOMPDF has more limited CSS support than the Chromium-based drivers.

### Chrome driver

```rust,no_run
use spatie_pdf::{PdfBuilder, drivers::{ChromeConfig, ChromeDriver}};

let pdf = PdfBuilder::new(ChromeDriver::trusted_network(ChromeConfig::default()));
pdf.html("<h1>Hello world!!</h1>").save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

## Laravel Boost

The PHP package's Boost integration does not run in Rust applications. The Markdown examples here compile and run with `cargo test --doc`.

## Publishing the config file

There is no vendor-publish command. Create a `PdfFactory` with your default builder and register `PdfServiceProvider` with your application. The provider merges `pdf.driver` and `pdf.cache` defaults without replacing application configuration. See [configuration](drivers/configuration.md).
