---
title: Using the WeasyPrint driver
weight: 5
---

The WeasyPrint driver uses [WeasyPrint](https://doc.courtbouillon.org/weasyprint/stable/) to generate PDFs. WeasyPrint is a Python-based PDF generation tool with excellent [CSS Paged Media](https://www.w3.org/TR/css-page-3/) support, making it a strong choice for documents that need repeating headers and footers, page counters, and fine-grained page layout control.

Unlike the Browsershot and Cloudflare drivers, it does not use a headless browser. Unlike DOMPDF, it supports modern CSS features beyond CSS 2.1.

It sits in a sweet spot between the two: no browser required, but with much better CSS support than DOMPDF.

## Getting started

First, install WeasyPrint on your system. Follow the [official installation guide](https://doc.courtbouillon.org/weasyprint/stable/first_steps.html) for your operating system.

Set the driver on your application's default builder:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use spatie_pdf::drivers::WeasyPrintDriver;

pdf.defaults(pdf.builder().set_driver(WeasyPrintDriver::default()));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

That's it. Your existing PDF code will now use WeasyPrint for generation:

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

The WeasyPrint driver supports the following PDF options:

- `format()` for paper format (A4, Letter, etc.)
- `paper_size()` for custom paper dimensions
- `margins()` for page margins (injected as `@page` CSS)
- `landscape()` / `orientation()` for page orientation
- `header_html()` / `header_view()` for repeating page headers via CSS Paged Media
- `footer_html()` / `footer_view()` for repeating page footers via CSS Paged Media

Tagged output requires a WeasyPrint version with `--pdf-tags`. Heading bookmarks are produced by WeasyPrint by default.

## Configuration

The WeasyPrint driver accepts these configuration options:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use spatie_pdf::drivers::WeasyPrintDriver;
use std::time::Duration;

let driver = WeasyPrintDriver {
    binary: "weasyprint".into(),
    timeout: Duration::from_secs(10),
    ..Default::default()
};
# assert_eq!(driver.timeout.as_secs(), 10);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

- **binary**: Path to the WeasyPrint binary. Defaults to `weasyprint`, which uses the system `$PATH`.
- **timeout**: Maximum time for PDF generation. Defaults to 30 seconds.
- **arguments**: Additional CLI arguments.

The process receives HTML through stdin, not a shell command. The adapter creates a private temporary stylesheet and deletes it after the render.

## Using WeasyPrint for specific PDFs only

If you want to use another driver as your default but switch to WeasyPrint for specific PDFs, use the `driver` method. Register it with `pdf.register_driver("weasyprint", driver)` during application setup:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, fake) = app::setup();
# pdf.register_driver("weasyprint", spatie_pdf::drivers::WeasyPrintDriver::default());
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.driver("weasyprint")?
    .view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf").await?;
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## How headers and footers work

WeasyPrint supports repeating headers and footers on every page using CSS Paged Media. The driver wraps your content in elements that use CSS `position: running()` and places them in `@page` margin boxes. This means headers and footers will repeat on every page automatically.

Page numbers and total pages use CSS counters (`counter(page)` and `counter(pages)`).

## Limitations

- WeasyPrint supports CSS 2.1 and large parts of CSS 3, including Paged Media. It does not support JavaScript or every browser layout feature.
- Scale, page ranges, browser overrides, and readiness return an error rather than being silently ignored.
- HTML can reference local files and network URLs. Use only trusted documents or a worker with restricted filesystem and egress.
- This is a direct binary adapter. No PHP wrapper is required.
