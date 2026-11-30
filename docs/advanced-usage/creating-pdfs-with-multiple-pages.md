---
title: Creating PDFs with multiple pages
weight: 1
---

This package offers a couple of HTML helpers to help you create PDFs with multiple pages.

## Setting a page break

To create a PDF with multiple pages, you can use the `PAGE_BREAK` HTML constant in your view. Using this will result in a new page being created in the PDF document.

So if you have a view like this, with your template engine inserting `PAGE_BREAK`...

```html
<div>
    Page 1
</div>

<div style="page-break-after: always;"></div>

<div>
    Page 2
</div>
```

... and you render this view using ...

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let path = "pages.pdf";
use serde_json::json;

pdf.view("view-with-multiple-pages", json!({})).save(path).await?;
# fake.assert_see(&["Page 1", "Page 2", spatie_pdf::PAGE_BREAK]);
# fake.assert_saved(|_, saved| saved == path);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

... the resulting PDF will have two pages, one with "Page 1" and one with "Page 2".

## Adding page numbers

To add page numbers to your PDF, you can use the `PAGE_NUMBER` and `TOTAL_PAGES` HTML constants in your view.

Imagine you have this footer view, with your template engine inserting those constants...

```html
<div>
    This is page <span class="pageNumber"></span> of <span class="totalPages"></span>
</div>
```

... and you render this view using ...

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let path = "pages.pdf";
use serde_json::json;

pdf.view("view-with-multiple-pages", json!({}))
    .footer_view("footer-view", json!({}))
    .save(path).await?;
# fake.assert_see(&["Page 1", "Page 2", spatie_pdf::PAGE_NUMBER, spatie_pdf::TOTAL_PAGES]);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

... the resulting PDF will have a footer on each page, with the page number and the total number of pages.

These counters work with Browsershot, Cloudflare, Chrome, Gotenberg and WeasyPrint. The DOMPDF driver does not support these counters. The package does not parse Blade directives; register your template engine's own syntax for the same HTML.
