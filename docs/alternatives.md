---
title: Alternatives
weight: 6
---

PDF uses Chrome Headless to generate PDFs when you select a browser driver. This is a great solution for most use cases. You can use any CSS you want, and it will be rendered correctly. However, generating a PDF this way can be resource intensive.

If you don't like the trade-off mentioned above, here are some alternatives to generate PDFs which don't use Chromium under the hood:

- [WeasyPrint](https://weasyprint.org/) for CSS Paged Media documents.
- [DOMPDF](https://github.com/dompdf/dompdf) for simpler HTML and CSS.
- [Typst](https://typst.app/) for typeset documents rather than HTML.
- [printpdf](https://crates.io/crates/printpdf) for constructing PDFs in Rust.

WeasyPrint and DOMPDF are available as drivers in this package. They do not have the same CSS and JavaScript support as Chromium.
