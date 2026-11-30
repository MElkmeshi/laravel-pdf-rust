---
title: Using the DOMPDF driver
weight: 4
---

The DOMPDF driver uses [dompdf/dompdf](https://github.com/dompdf/dompdf) to generate PDFs entirely in PHP. Unlike the Browsershot and Cloudflare drivers, it does not require Node.js, Chrome, Docker, or any external service. The Rust adapter calls it through the PHP bridge.

This makes it a great choice for simple PDFs, shared hosting environments, or situations where you can't install a browser.

**Note:** DOMPDF does not support all CSS. It handles CSS 2.1 and some CSS 3 properties, but modern layout features like flexbox and grid are not supported. Use tables or floats for layout. If you need full CSS support, use the Browsershot or Cloudflare driver instead.

## Getting started

Install PHP 8.2+ and the dompdf package in your application:

```bash
composer require dompdf/dompdf
```

Supply its Composer autoloader to the bridge and set it on your default builder:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use spatie_pdf::drivers::{PhpBridgeDriver, PhpEngine};

pdf.defaults(pdf.builder().set_driver(
    PhpBridgeDriver::new(PhpEngine::Dompdf, "/app/vendor/autoload.php"),
));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

That's it. Your existing PDF code will now use DOMPDF for generation:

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

The DOMPDF driver supports the following PDF options:

- `format()` for paper format (A4, Letter, Legal, etc.)
- `paper_size()` for custom paper dimensions
- `margins()` for page margins (injected as `@page` CSS)
- `landscape()` / `orientation()` for page orientation
- `header_html()` / `header_view()` prepended to the body content
- `footer_html()` / `footer_view()` appended to the body content

Metadata and encryption run after rendering, as with all drivers.

## Configuration

The DOMPDF driver accepts these configuration options on the PHP bridge:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use serde_json::json;
use spatie_pdf::drivers::{PhpBridgeDriver, PhpEngine};

let mut driver = PhpBridgeDriver::new(PhpEngine::Dompdf, "/app/vendor/autoload.php");
driver.config = json!({
    "is_remote_enabled": false,
    "chroot": "/app/public",
    "font_dir": "/app/storage/fonts",
    "font_cache": "/app/storage/fonts",
});
# assert_eq!(driver.config["is_remote_enabled"], false);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

- **is_remote_enabled**: Set to `true` if your HTML references external images or CSS files via URLs.
- **chroot**: The base path for local file access. Defaults to DOMPDF's built-in setting. Restrict it to the assets the document is allowed to read.
- **font_dir**: The folder where DOMPDF stores fonts loaded via `@font-face`. Point it outside `vendor`, for example to your application's `storage/fonts`, so DOMPDF never writes into your vendor folder at runtime. The folder must exist and be writable.
- **font_cache**: The folder where DOMPDF caches font metrics. Defaults to `font_dir`.

Configure `php`, `autoload`, and `timeout` on the driver.

## Using DOMPDF for specific PDFs only

If you want to use another driver as your default but switch to DOMPDF for specific PDFs, use the `driver` method. Register it with `pdf.register_driver("dompdf", driver)` during application setup:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, fake) = app::setup();
# pdf.register_driver("dompdf", spatie_pdf::drivers::PhpBridgeDriver::new(spatie_pdf::drivers::PhpEngine::Dompdf, "/app/vendor/autoload.php"));
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.driver("dompdf")?
    .view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf").await?;
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## How margins work

DOMPDF does not have a dedicated margin API. Instead, this driver injects an `@page { margin: ... }` CSS rule into your HTML. This means margins are applied via CSS, which works well for most use cases.

## How headers and footers work

Unlike the Chromium-based drivers, DOMPDF does not support repeating HTML headers and footers on every page. Instead, the header HTML is prepended and the footer HTML is appended to the body content. They are not Chromium's isolated repeating header and footer templates.

If you need repeating headers and footers on every page, consider using the Browsershot or Cloudflare driver instead.

## Limitations

- DOMPDF supports CSS 2.1 and some CSS 3, not JavaScript, grid or full flexbox.
- Browser-only settings (scale, ranges, tags, outline, readiness and Puppeteer overrides) return an error.
- This adapter executes the installed DOMPDF engine through PHP.
