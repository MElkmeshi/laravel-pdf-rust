---
title: Creating PDFs with multiple pages
weight: 1
---

This package offers a couple of HTML helpers to help you create PDFs with multiple pages.

## Setting a page break

To create a PDF with multiple pages, you can use the `PAGE_BREAK` HTML constant in your view. Using this will result in a new page being created in the PDF document.

```rust
use spatie_pdf::{PdfBuilder, PAGE_BREAK, PAGE_NUMBER, TOTAL_PAGES, testing::FakeDriver};

let pdf = PdfBuilder::new(FakeDriver)
    .html(format!("<div>Page 1</div>{PAGE_BREAK}<div>Page 2</div>"))
    .footer_html(format!("<div style='font-size:12px'>This is page {PAGE_NUMBER} of {TOTAL_PAGES}</div>"));
assert!(pdf.contains("Page 2")?);
# Ok::<(), spatie_pdf::Error>(())
```

The resulting real PDF will have two pages, one with "Page 1" and one with "Page 2".

## Adding page numbers

To add page numbers to your PDF, you can use `PAGE_NUMBER` and `TOTAL_PAGES` in the footer view. The resulting PDF will have a footer on each page, with the page number and the total number of pages.

These counters work with the Browsershot, Cloudflare, Chrome, Gotenberg and WeasyPrint adapters. DOMPDF does not support these counters. Your template engine can register its own syntax for the same HTML; the PDF package does not parse Blade.
