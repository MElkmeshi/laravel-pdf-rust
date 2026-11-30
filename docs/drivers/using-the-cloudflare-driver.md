---
title: Using the Cloudflare driver
weight: 3
---

The Cloudflare driver uses [Cloudflare's Browser Run API](https://developers.cloudflare.com/browser-run/) to generate PDFs. Unlike the Browsershot driver, it does not require Node.js or a Chrome binary on your server. Instead, it makes a simple HTTP call to Cloudflare's API, which renders your HTML and returns a PDF.

This approach was inspired by this tweet by [Dries Vints](https://x.com/driesvints/status/2016131972477632850).

## Getting started

1. Make sure you have a [Cloudflare account](https://dash.cloudflare.com/sign-up).
2. In the Cloudflare dashboard, go to **Manage account > Account API tokens** in the sidebar.
3. Click **Create Token** and create a token with the **Account.Browser Run** permission (both read and edit/write).

![Cloudflare API tokens page](../images/cloudflare-api-tokens.jpg)

Read the account ID and API token from application configuration:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
# let account_id = "your-account-id";
# let api_token = "your-api-token";
use spatie_pdf::drivers::CloudflareDriver;

pdf.defaults(pdf.builder().set_driver(
    CloudflareDriver::new(account_id, api_token)?,
));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

That's it. Your existing PDF code will now use Cloudflare for generation:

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

The Cloudflare driver supports the following PDF options:

- `format()` for paper format (A4, Letter, etc.)
- `paper_size()` for custom paper dimensions
- `margins()` for page margins
- `tagged()` to generate tagged (accessible) PDF
- `document_outline()` to generate a document outline (bookmarks)
- `landscape()` / `orientation()` for page orientation
- `header_view()` / `header_html()` for page headers
- `footer_view()` / `footer_html()` for page footers

Scale and page ranges are also supported. Custom paper size uses `@page` CSS and `preferCSSPageSize` rather than unsupported width and height fields.

## Using Cloudflare for specific PDFs only

If you want to use Browsershot as your default driver but switch to Cloudflare for specific PDFs, you can use the `driver` method. Register a configured driver with `pdf.register_driver("cloudflare", driver)` during application setup:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, fake) = app::setup();
# pdf.register_driver("cloudflare", spatie_pdf::drivers::CloudflareDriver::new("your-account-id", "your-api-token")?);
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.driver("cloudflare")?
    .view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf").await?;
# fake.assert_saved(|pdf, path| path == "invoice.pdf" && pdf.document.options.format == Some(Format::A4));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Make sure you have the Cloudflare credentials configured, even if Cloudflare is not the default driver.

## Limits

Check the [Cloudflare Browser Run limits page](https://developers.cloudflare.com/browser-run/limits/) for the latest plan limits. The Rust adapter has a 60-second HTTP timeout and 64 MiB response limit by default; both are configurable fields.

## Limitations

- The Cloudflare driver only supports PDF output. Saving as PNG (screenshots) is not supported.
- Explicit readiness waiting is not supported by this adapter.
- JavaScript execution depends on Cloudflare's Browser Run API behavior. Complex scripts may behave differently than in a local Chromium instance.
- Redirects are not followed. HTTP errors contain the status, not potentially sensitive response bodies.
