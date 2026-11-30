---
title: Using the Gotenberg driver
weight: 5
---

The Gotenberg driver uses [Gotenberg](https://gotenberg.dev) to generate PDFs. Gotenberg is an open-source, Docker-based API for converting HTML, Markdown, and Office documents to PDF. It runs as a standalone service using headless Chromium under the hood.

This is a great choice when you want to offload PDF generation to a separate service, especially in containerized or microservice environments.

## Getting started

1. Start a Gotenberg instance using Docker:

```bash
docker run --rm -p 3000:3000 gotenberg/gotenberg:8
```

Or add it to your `docker-compose.yml`:

```yaml
services:
  gotenberg:
    image: gotenberg/gotenberg:8
    ports:
      - "3000:3000"
```

2. Set the driver on your application's default builder:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use spatie_pdf::drivers::GotenbergDriver;

pdf.defaults(pdf.builder().set_driver(GotenbergDriver::new("http://localhost:3000")));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

That's it. Your existing PDF code will now use Gotenberg for generation:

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

The Gotenberg driver supports the following PDF options:

- `format()` for paper format (A4, Letter, etc.)
- `paper_size()` for custom paper dimensions
- `margins()` for page margins
- `landscape()` / `orientation()` for page orientation
- `scale()` for page rendering scale
- `page_ranges()` for specific pages to include
- `tagged()` to generate tagged (accessible) PDF
- `document_outline()` to generate a document outline (bookmarks)
- `header_view()` / `header_html()` for page headers (repeated on every page)
- `footer_view()` / `footer_html()` for page footers (repeated on every page)
- `wait_until_ready()` to wait for a JavaScript readiness signal before capturing

## Waiting for readiness

Because Gotenberg renders with headless Chromium, it can wait for a JavaScript expression to become truthy before capturing the PDF. Call `wait_until_ready()` on the builder to defer capturing until your view signals it is done rendering:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let report = app::Report;
use serde_json::json;

pdf.view("pdfs.report", json!({"report": report}))
    .wait_until_ready()
    .save("report.pdf").await?;
# fake.assert_saved(|pdf, path| path == "report.pdf" && pdf.request.options.readiness.is_some());
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The readiness expression is sent to Gotenberg as its `waitForExpression` field. The HTTP timeout has at least the requested timeout plus five seconds of headroom. Configure the service's API timeout to allow enough time too. See [Waiting for readiness](../advanced-usage/waiting-for-readiness.md) for the full details.

## Headers and footers

Gotenberg supports repeating headers and footers on every page, just like the Browsershot and Cloudflare drivers. Header and footer HTML is sent as separate HTML documents to Gotenberg.

Note that Gotenberg requires header and footer HTML to be complete HTML documents. You can use CSS classes like `pageNumber` and `totalPages` for dynamic content:

```html
<html>
<head><style>p { font-size: 10px; }</style></head>
<body>
    <p>Page <span class="pageNumber"></span> of <span class="totalPages"></span></p>
</body>
</html>
```

Headers and footers do not inherit CSS from the main HTML. Set their font size explicitly and leave enough space in the top and bottom margins.

The adapter has a 60-second HTTP timeout and 64 MiB response limit by default. Redirects are not followed. Use `basic_auth` on the driver if your service requires authentication.
