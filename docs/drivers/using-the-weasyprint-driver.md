---
title: Using the WeasyPrint driver
weight: 5
---

The WeasyPrint driver uses [WeasyPrint](https://doc.courtbouillon.org/weasyprint/stable/) to generate PDFs. WeasyPrint is a Python-based PDF generation tool with excellent [CSS Paged Media](https://www.w3.org/TR/css-page-3/) support, making it a strong choice for documents that need repeating headers and footers, page counters, and fine-grained page layout control.

Unlike the Browsershot and Cloudflare drivers, it does not use a headless browser. Unlike DOMPDF, it supports modern CSS features beyond CSS 2.1.

## Getting started

First, install WeasyPrint on your system. Follow the [official installation guide](https://doc.courtbouillon.org/weasyprint/stable/first_steps.html) for your operating system.

```rust,no_run
use spatie_pdf::{PdfBuilder, Format, drivers::WeasyPrintDriver};

PdfBuilder::new(WeasyPrintDriver::default())
    .html("<h1>Invoice</h1>")
    .format(Format::A4)
    .save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

## Supported options

The WeasyPrint driver supports format, custom paper dimensions, margins, orientation, repeating headers and footers, and CSS page counters. Tagged output requires a WeasyPrint version with `--pdf-tags`. Heading bookmarks are produced by WeasyPrint by default.

## Configuration

The driver contains a `binary` path (defaults to `weasyprint` on `$PATH`), `timeout` (30 seconds), and additional CLI `arguments`. The process receives HTML through stdin, not a shell command. The adapter creates a private temporary stylesheet and deletes it after the render.

## Using WeasyPrint for specific PDFs only

Register it with `factory.register_driver("weasyprint", driver)`, then use `factory.driver("weasyprint")?` for the PDFs that need it.

## How headers and footers work

WeasyPrint supports repeating headers and footers on every page using CSS Paged Media. The driver wraps your content in elements that use CSS `position: running()` and places them in `@page` margin boxes. This means headers and footers will repeat on every page automatically.

Page numbers and total pages use CSS counters (`counter(page)` and `counter(pages)`).

## Limitations

- WeasyPrint supports CSS 2.1 and large parts of CSS 3, including Paged Media. It does not support JavaScript or every browser layout feature.
- Scale, page ranges, browser overrides, and readiness return an error rather than being silently ignored.
- HTML can reference local files and network URLs. Use only trusted documents or a worker with restricted filesystem and egress.
- This is a direct binary adapter. No PHP wrapper is required.
