---
title: Formatting PDFs
weight: 3
---

There are various options to customize the output of the PDFs. You can change the page size, the orientation, the margins, and much more!

## Setting a header and footer

You can set a header and footer on every page of the PDF. You can use the `header_view` and `footer_view` methods to set the HTML for the header and footer.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .header_view("pdf.invoice.header", json!({}))
    .footer_view("pdf.invoice.footer", json!({}))
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.document.header_view.as_ref().unwrap().name == "pdf.invoice.header" && pdf.document.footer_view.as_ref().unwrap().name == "pdf.invoice.footer");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

You can also use the `header_html` and `footer_html` methods to set the HTML for the header and footer.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .header_html("<div>My header</div>")
    .footer_html("<div>My footer</div>")
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_see(&["My header", "My footer"]);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The header and footer do not use the CSS set in the main view. In your header and footer HTML, you should add any CSS you need. Here's an example footer view:

```html
<style>
footer {
    font-size: 12px;
}
</style>

<footer>
  This is the footer
</footer>
```

Inside the footer, you can use the following HTML constants:

- `PAGE_NUMBER`: The current page number
- `TOTAL_PAGES`: The total number of pages

These counters work with Browsershot, Cloudflare, Chrome, Gotenberg and WeasyPrint. The DOMPDF driver does not support these counters. Your template engine can insert the constants; the package does not parse Blade directives.

### Display Images in Headers and Footers

You can add an image using `inlined_image`. Load the image through your application's authorized file or HTTP adapter, then pass its bytes and MIME type. The helper does not read paths or fetch URLs implicitly.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let directory = tempfile::tempdir()?;
# std::fs::create_dir(directory.path().join("assets"))?;
# std::fs::write(directory.path().join("assets/logo.png"), b"image fixture")?;
# let public_path = directory.path();
use spatie_pdf::inlined_image;

let logo = std::fs::read(public_path.join("assets/logo.png"))?;
let image = inlined_image(&logo, "image/png")?;
# assert!(image.starts_with("<img src=\"data:image/png;base64,"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

### Header and footer caveats

Headers and footers are rendered by Chromium in a separate, isolated document. This applies to the Chrome, Browsershot, Gotenberg, and Cloudflare drivers, and it has a few consequences worth knowing about.

**Set a font size explicitly.** The isolated document uses a tiny default font size (roughly 1px), so text will be nearly invisible unless you set your own. Always define a `font-size` in your header and footer CSS.

```html
<style>
    html {
        font-size: 16px;
    }
</style>
```

**The header and footer span the full page width.** The left and right page margins you set with `margins()` apply to the main content, not to the header and footer. To line them up with your content, add matching horizontal padding yourself. If your left and right margins are `0.39in`, use:

```html
<style>
    body {
        margin: 0;
        padding: 0 0.39in;
    }
</style>
```

**Avoid `width: 100%`.** Because the header and footer already span the full paper width, `width: 100%` overflows the page even with `box-sizing: border-box`. Rely on the body padding above instead of setting an explicit width, or subtract your horizontal margins from the width:

```css
.header {
    width: calc(100% - 0.78in); /* left margin plus right margin */
}
```

**Make room for the header and footer with your top and bottom margins.** Chromium draws the header inside the top margin and the footer inside the bottom margin. It does not enlarge those margins to fit their content, so if a margin is smaller than the rendered header or footer, it will overlap your main content. Increase the top and bottom margins until there is enough room.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let data = serde_json::json!({"invoice": app::Invoice::factory().create()});
use spatie_pdf::Unit;

pdf.view("pdf.invoice", data.clone())
    .margins(0.9, 0.39, 0.6, 0.39, Unit::Inch)
    .header_view("pdf.header", data.clone())
    .footer_view("pdf.footer", data)
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.margins.unwrap().top == 0.9 && pdf.request.options.margins.unwrap().bottom == 0.6);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Page orientation

By default, all PDFs are created in portrait mode. You can change this by calling the `landscape` method.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .landscape()
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.orientation == spatie_pdf::Orientation::Landscape);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Alternatively, you can use the `orientation` method.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Orientation;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .orientation(Orientation::Landscape)
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.orientation == Orientation::Landscape);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Paper format

By default, Chromium PDFs are created in Letter format. You can change this by calling the `format` method. DOMPDF retains its A4 default; WeasyPrint is normalized to Letter by this adapter.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .format(Format::A3)
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.format == Some(Format::A3));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

These are the available formats of the `Format` enum:

```text
Letter: 8.5in  x  11in
Legal: 8.5in  x  14in
Tabloid: 11in  x  17in
Ledger: 17in  x  11in
A0: 33.1in  x  46.8in
A1: 23.4in  x  33.1in
A2: 16.54in  x  23.4in
A3: 11.7in  x  16.54in
A4: 8.27in  x  11.7in
A5: 5.83in  x  8.27in
A6: 4.13in  x  5.83in
```

## Paper size

If you don't want to use standardized formats, you can also use the `paper_size` method instead.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let order = serde_json::json!({"id": 12345});
use serde_json::json;
use spatie_pdf::Unit;

pdf.view("pdf.receipt", json!({"order": order}))
    .paper_size(57.0, 500.0, Unit::Millimeter)
    .save("/some/directory/receipt-12345.pdf").await?;
# fake.assert_saved(|pdf, path| path.ends_with("receipt-12345.pdf") && pdf.request.options.paper_size.unwrap().width == 57.0 && pdf.request.options.paper_size.unwrap().height == 500.0);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Page margins

Margins can be set using the `margins` method. Rust requires an explicit unit.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
# let (top, right, bottom, left) = (22.0, 11.0, 18.0, 13.0);
use serde_json::json;
use spatie_pdf::Unit;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .margins(top, right, bottom, left, Unit::Millimeter)
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.margins == Some(spatie_pdf::Margins { top, right, bottom, left, unit: Unit::Millimeter }));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

You can give a custom unit to `margins` as the fifth parameter.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
# let (top, right, bottom, left) = (22.0, 11.0, 18.0, 13.0);
use serde_json::json;
use spatie_pdf::Unit;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .margins(top, right, bottom, left, Unit::Pixel)
    .save("/some/directory/invoice-april-2022.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.margins == Some(spatie_pdf::Margins { top, right, bottom, left, unit: Unit::Pixel }));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Scale

You can scale the content of the PDF using the `scale` method. The value must be between 0.1 and 2.0.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .scale(0.75)
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.scale == Some(0.75));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Scale is supported by Browsershot, Cloudflare, Chrome and Gotenberg. DOMPDF and WeasyPrint reject this option.

## Page ranges

You can select specific pages to include in the output using the `page_ranges` method. The format supports individual pages and ranges.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let report = app::Report;
use serde_json::json;

pdf.view("pdf.report", json!({"report": report}))
    .page_ranges("1-3, 5")
    .save("/some/directory/report.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.page_ranges.as_deref() == Some("1-3, 5"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Page ranges are supported by Browsershot, Cloudflare, Chrome and Gotenberg. DOMPDF and WeasyPrint reject this option.

## Tagged PDF

You can generate a tagged (accessible) PDF using the `tagged` method. Tagged PDFs include structural information that makes them accessible to screen readers.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .tagged()
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.tagged);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Support depends on the driver and engine version. DOMPDF rejects this option.

## Document outline

You can generate a document outline (bookmarks) using the `document_outline` method. The outline is built from the headings in your view, and lets readers jump to a section from the sidebar of their PDF viewer.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let report = app::Report;
use serde_json::json;

pdf.view("pdf.report", json!({"report": report}))
    .document_outline()
    .save("/some/directory/report.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.document_outline);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Native Chrome forwards the DevTools outline flag; WeasyPrint creates bookmarks from headings by default. DOMPDF rejects this option.

## PDF metadata

You can set PDF document metadata such as title, author, subject, and keywords using the `meta` method. This metadata is displayed in PDF viewers, for example, the title is shown in the browser tab when viewing a PDF inline.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::PdfMetadata;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .meta(PdfMetadata {
        title: Some("Invoice #123".into()),
        author: Some("Acme Corp".into()),
        subject: Some("Monthly invoice".into()),
        keywords: Some("invoice, acme, april".into()),
        creator: Some("My Application".into()),
        ..Default::default()
    })
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.document.metadata.as_ref().unwrap().subject.as_deref() == Some("Monthly invoice"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

All fields are optional. Only the fields you specify will be included in the new PDF information dictionary.

You can also set a creation date. It accepts a raw PDF date string; format application dates before building metadata.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
# let creation_date = "D:20261123120000+01'00'".to_owned();
use serde_json::json;
use spatie_pdf::PdfMetadata;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .meta(PdfMetadata {
        title: Some("Invoice #123".into()),
        creation_date: Some(creation_date),
        ..Default::default()
    })
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.document.metadata.as_ref().unwrap().creation_date.as_deref() == Some("D:20261123120000+01'00'"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Metadata works with all drivers.

## Conditional formatting

You can conditionally apply formatting options using the `when` and `unless` methods. This is useful when you want to change the PDF output based on some condition without breaking the method chain.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .when(invoice.is_landscape(), |pdf| pdf.landscape())
    .when(invoice.has_letterhead(), |pdf| {
        pdf.header_view("pdf.letterhead", json!({"company": invoice.company}))
    })
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.orientation == spatie_pdf::Orientation::Landscape && pdf.document.header_view.as_ref().unwrap().name == "pdf.letterhead");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The `unless` method works the opposite way:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let report = app::Report;
use serde_json::json;
use spatie_pdf::Unit;

pdf.view("pdf.report", json!({"report": report}))
    .unless(report.is_compact(), |pdf| {
        pdf.margins(20.0, 15.0, 20.0, 15.0, Unit::Millimeter)
    })
    .save("/some/directory/report.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.margins.unwrap().top == 20.0 && pdf.request.options.margins.unwrap().left == 15.0);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Debugging

You can use `dbg!` on the builder to inspect its current state:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

dbg!(pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .landscape())
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|_, path| path == "/some/directory/invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Encryption passwords are omitted from `Debug`. HTML and view data may still contain sensitive application data.

## Background color

All Chromium adapters request background printing. You can control color adjustment using CSS:

```html
<style>
    html {
        -webkit-print-color-adjust: exact;
    }
</style>
```

Alternatively you can set `print-color-adjust` as `economy` to generate the PDF document in economy mode.

Or you can set a transparent background using Browsershot:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let target_path = "test.pdf";
use serde_json::json;

pdf.view("test", json!({}))
    .browser_options(|options| {
        options.insert("omitBackground".into(), json!(true));
    })
    .save(target_path).await?;
# fake.assert_browser_options(|options| options.get("omitBackground") == Some(&json!(true)));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```
