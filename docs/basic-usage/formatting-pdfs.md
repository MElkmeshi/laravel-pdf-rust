---
title: Formatting PDFs
weight: 3
---

There are various options to customize the output of the PDFs. You can change the page size, the orientation, the margins, and much more!

## Setting a header and footer

You can set a header and footer on every page of the PDF. You can use the `header_view` and `footer_view` methods to set the HTML for the header and footer. Both take a view name and JSON data, just like `view`.

You can also use the `header_html` and `footer_html` methods to set the HTML for the header and footer.

```rust
use spatie_pdf::{PdfBuilder, Format, Unit, Orientation, PdfMetadata, testing::FakeDriver};

let pdf = PdfBuilder::new(FakeDriver)
    .html("<h1>Invoice #123</h1>")
    .header_html("<div style='font-size:12px'>My header</div>")
    .footer_html("<div style='font-size:12px'>My footer</div>")
    .format(Format::A4)
    .orientation(Orientation::Landscape)
    .margins(22.0, 11.0, 18.0, 13.0, Unit::Millimeter)
    .scale(0.75)
    .page_ranges("1-3, 5")
    .tagged()
    .document_outline()
    .meta(PdfMetadata {
        title: Some("Invoice #123".into()),
        author: Some("Acme Corp".into()),
        ..Default::default()
    });
assert_eq!(pdf.request()?.options.orientation, Orientation::Landscape);
# Ok::<(), spatie_pdf::Error>(())
```

The header and footer do not use the CSS set in the main view. In your header and footer HTML, you should add any CSS you need.

Inside the footer, you can use the `PAGE_NUMBER` and `TOTAL_PAGES` HTML constants. DOMPDF does not replace these counters; WeasyPrint uses CSS counters.

### Display Images in Headers and Footers

You can add an image using `inlined_image(bytes, mime)?`. Load local or remote images through your application's authorized file or HTTP adapter. The helper never fetches a URL or reads a path implicitly.

### Header and footer caveats

Headers and footers are rendered by Chromium in a separate, isolated document. This applies to the Chrome, Browsershot, Gotenberg, and Cloudflare drivers, and it has a few consequences worth knowing about.

**Set a font size explicitly.** The isolated document uses a tiny default font size (roughly 1px), so text will be nearly invisible unless you set your own. Always define a `font-size` in your header and footer CSS.

**The header and footer span the full page width.** The left and right page margins you set with `margins()` apply to the main content, not to the header and footer. To line them up with your content, add matching horizontal padding yourself.

**Avoid `width: 100%`.** Because the header and footer already span the full paper width, `width: 100%` can overflow the page even with `box-sizing: border-box`. Rely on body padding instead of setting an explicit width, or subtract your horizontal margins from the width.

**Make room for the header and footer with your top and bottom margins.** Chromium draws the header inside the top margin and the footer inside the bottom margin. It does not enlarge those margins to fit their content, so if a margin is smaller than the rendered header or footer, it will overlap your main content.

## Page orientation

By default, all PDFs are created in portrait mode. You can change this by calling the `landscape` method. Alternatively, you can use `orientation(Orientation::Landscape)`. Use `portrait()` to switch back.

## Paper format

By default, Chromium PDFs are created in Letter format. You can change this by calling the `format` method. DOMPDF retains its A4 default; WeasyPrint is normalized to Letter by this adapter.

The available formats are `Letter`, `Legal`, `Tabloid`, `Ledger`, and `A0` through `A6`. `Format::inches()` returns the dimensions used by the adapters. Custom paper size takes precedence over a named format.

## Paper size

If you don't want to use standardized formats, you can also use `paper_size(57.0, 500.0, Unit::Millimeter)` instead.

## Page margins

Margins can be set using `margins(top, right, bottom, left, unit)`. Rust requires an explicit unit. The available units are `Millimeter`, `Centimeter`, `Inch`, and `Pixel` (96 pixels per inch).

## Scale

You can scale the content of the PDF using the `scale` method. The value must be between 0.1 and 2.0. DOMPDF and WeasyPrint reject this option.

## Page ranges

You can select specific pages to include in the output using the `page_ranges` method. The format supports individual pages and ranges, such as `"1-3, 5"`. DOMPDF and WeasyPrint reject this option.

## Tagged PDF

You can generate a tagged (accessible) PDF using the `tagged` method. Tagged PDFs include structural information that makes them accessible to screen readers. Support depends on the driver and engine version. DOMPDF rejects this option.

## Document outline

You can generate a document outline (bookmarks) using the `document_outline` method. The outline is built from the headings in your view, and lets readers jump to a section from the sidebar of their PDF viewer. Native Chrome forwards the DevTools outline flag; WeasyPrint creates bookmarks from headings by default. DOMPDF rejects this option.

## PDF metadata

You can set PDF document metadata such as title, author, subject, and keywords using the `meta` method. This metadata is displayed in PDF viewers, for example, the title is shown in the browser tab when viewing a PDF inline.

All fields on `PdfMetadata` are optional. Only the fields you specify will be included in the new PDF information dictionary. The available fields are `title`, `author`, `subject`, `keywords`, `creator`, and `creation_date`. A creation date is a raw PDF date string, such as `D:20261123120000+01'00'`.

Metadata works with all drivers.

## Conditional formatting

You can conditionally apply formatting options using the `when` and `unless` methods. This is useful when you want to change the PDF output based on some condition without breaking the method chain.

```rust
use spatie_pdf::{PdfBuilder, testing::FakeDriver};

let compact = false;
let pdf = PdfBuilder::new(FakeDriver)
    .when(true, PdfBuilder::landscape)
    .unless(compact, |pdf| pdf.header_html("<div>Full report</div>"));
assert!(pdf.document.header_html.is_some());
```

## Debugging

Use Rust's `dbg!(&pdf)` to inspect the builder's current state. Encryption passwords are omitted from `Debug`. HTML and view data may still contain sensitive application data.

## Background color

All Chromium adapters request background printing. You can control color adjustment using CSS:

```html
<style>
    html { -webkit-print-color-adjust: exact; }
</style>
```

Alternatively, set `print-color-adjust: economy` to generate the document in economy mode. Browsershot also accepts a `printBackground` override through `browser_options`.
