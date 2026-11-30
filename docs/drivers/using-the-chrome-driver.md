---
title: Using the Chrome driver
weight: 5
---

The Chrome driver uses the DevTools protocol to generate PDFs directly from Rust. It is a good fit when you want a Chromium-based driver without bringing in Node.js or Puppeteer.

## Getting started

Make sure Chrome or Chromium is installed on the machine that generates the PDFs. The driver does not download or bundle a browser for you.

Set the driver on your application's default builder:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use spatie_pdf::drivers::{ChromeConfig, ChromeDriver};

pdf.defaults(pdf.builder().set_driver(
    ChromeDriver::trusted_network(ChromeConfig::default()),
));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

That's it. Your existing PDF code will now use the Chrome driver:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf").await?;
# fake.assert_view_is("pdfs.invoice");
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Supported options

The Chrome driver supports the following PDF options:

- `format()` for paper format (A4, Letter, Legal, etc.)
- `paper_size()` for custom paper dimensions
- `margins()` for page margins
- `landscape()` / `orientation()` for page orientation
- `scale()` for page rendering scale
- `page_ranges()` for specific pages to include
- `header_view()` / `header_html()` for page headers
- `footer_view()` / `footer_html()` for page footers

It also supports readiness waiting. Current Chromium supports tagged PDFs and document outlines through DevTools flags. Unsupported browser versions return an error instead of silently ignoring those flags.

## Configuration

The Chrome driver accepts these configuration options:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use spatie_pdf::drivers::ChromeConfig;
use std::time::Duration;

let config = ChromeConfig {
    binary: "/usr/bin/google-chrome-stable".into(),
    no_sandbox: false,
    startup_timeout: Duration::from_secs(30),
    operation_timeout: Duration::from_millis(5000),
    flags: vec![],
    environment: Default::default(),
};
# assert!(!config.no_sandbox);
# assert_eq!(config.operation_timeout.as_millis(), 5000);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

- **binary**: The path to the Chrome or Chromium executable. Defaults to `chromium` on `$PATH`; configure the path on macOS and Windows.
- **no_sandbox**: Disables Chrome's sandbox. Keep this false unless your already isolated worker cannot use Chromium's sandbox.
- **startup_timeout**: Maximum time to wait for Chrome to start. Defaults to 30 seconds.
- **operation_timeout**: Maximum time to wait for Chrome operations, including setting HTML and generating PDF output. Defaults to 30 seconds.
- **flags**: Additional Chrome command-line flags.
- **environment**: Environment variables passed to the Chrome process.

A fresh temporary profile is used for every render. Persistent user profiles are deliberately not shared between renders, and there is no separate HTML-loading timeout.

## Using Chrome for specific PDFs only

If you want to use another driver as your default but switch to Chrome for specific PDFs, use the `driver` method. Register the configured driver with `pdf.register_driver("chrome", driver)` during application setup:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, fake) = app::setup();
# pdf.register_driver("chrome", spatie_pdf::drivers::ChromeDriver::trusted_network(Default::default()));
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.driver("chrome")?
    .view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf").await?;
# fake.assert_saved(|pdf, path| path == "invoice.pdf" && pdf.document.options.format == Some(Format::A4));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Limitations

- Chrome can load URLs and local resources from supplied HTML. `trusted_network` is an explicit acknowledgement, not an SSRF filter. Run untrusted documents in an isolated worker with restricted filesystem and egress.
- In Docker or other locked-down environments, you may need to enable `no_sandbox`.
- This driver only documents and exposes the options supported by this package. If you need deeper Chromium customization, use the Browsershot driver instead.
- Puppeteer-specific overrides are rejected. Use `ChromeConfig` for process configuration.
