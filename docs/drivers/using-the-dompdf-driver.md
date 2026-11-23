---
title: Using the DOMPDF driver
weight: 4
---

The DOMPDF driver uses [dompdf/dompdf](https://github.com/dompdf/dompdf) to generate PDFs. It is a good fit for simpler documents that don't need a browser engine.

## Getting started

Install PHP and `composer require dompdf/dompdf` in your application. Supply its Composer autoloader to the bridge:

```rust,no_run
use spatie_pdf::{PdfBuilder, Format, drivers::{PhpBridgeDriver, PhpEngine}};

PdfBuilder::new(PhpBridgeDriver::new(PhpEngine::Dompdf, "/app/vendor/autoload.php"))
    .html("<h1>Invoice</h1>")
    .format(Format::A4)
    .save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

## Supported options

DOMPDF supports named paper format, custom dimensions, margins, orientation, and body header/footer blocks. Metadata and encryption run after rendering, as with all drivers.

## Configuration

The bridge's `config` object accepts `is_remote_enabled` (false by default), `chroot`, `font_dir`, and `font_cache`. Configure `php`, `autoload`, and `timeout` on the driver. Restrict chroot to the assets the document is allowed to read.

## Using DOMPDF for specific PDFs only

Register it with `factory.register_driver("dompdf", driver)` and select `factory.driver("dompdf")?`.

## How margins work

Margins are injected as `@page` CSS using the unit you specify.

## How headers and footers work

Headers and footers are merged into the document body. They are not Chromium's isolated repeating header and footer templates. Use DOMPDF's own paged-layout facilities when needed.

## Limitations

- DOMPDF supports CSS 2.1 and some CSS 3, not JavaScript, grid or full flexbox.
- Browser-only settings (scale, ranges, tags, outline, readiness and Puppeteer overrides) return an error.
- This adapter deliberately uses the real PHP engine; it is not a pure-Rust reimplementation of DOMPDF. See [PARITY.md](../../PARITY.md).
