---
title: Introduction
weight: 1
---

This package provides a simple way to create PDFs in Rust apps. It uses a driver-based architecture, so you can choose between different PDF generation backends:

- **Chrome**: Talks directly to a local Chrome or Chromium binary. No Node.js or PHP needed.
- **Browsershot**: Uses [Chromium](https://www.chromium.org/chromium-projects/) via [Browsershot](https://spatie.be/docs/browsershot) to generate PDFs from HTML. Requires the PHP bridge, Node.js and a Chrome/Chromium binary.
- **Gotenberg**: Uses [Gotenberg](https://gotenberg.dev), an open-source Docker-based API with headless Chromium. Great for containerized and microservice environments.
- **Cloudflare**: Uses [Cloudflare's Browser Run API](https://developers.cloudflare.com/browser-run/) to generate PDFs with a simple HTTP call. No Node.js or Chrome binary needed.
- **WeasyPrint**: Uses [WeasyPrint](https://doc.courtbouillon.org/weasyprint/stable/) for Python-based PDF generation with excellent CSS Paged Media support. Requires the WeasyPrint binary.
- **DOMPDF**: Uses [dompdf/dompdf](https://github.com/dompdf/dompdf) through the PHP bridge. No Node.js or Docker needed.

The Browsershot, Gotenberg, Cloudflare, and Chrome drivers support modern CSS features like grid and flexbox, or even a framework like Tailwind, to create beautiful PDFs. The WeasyPrint driver supports CSS Paged Media, making it a strong choice for documents with repeating headers/footers and page counters. The DOMPDF driver supports CSS 2.1 and some CSS 3 properties, making it ideal for simpler PDFs that don't need advanced layout features.

Here's a quick example:

```rust,no_run
use spatie_pdf::{PdfBuilder, Format, drivers::{ChromeConfig, ChromeDriver}};

let pdf = PdfBuilder::new(ChromeDriver::trusted_network(ChromeConfig::default()))
    .html("<h1>Invoice #123</h1>")
    .format(Format::A4)
    .name("your-invoice.pdf");
pdf.save("invoice.pdf")?;
let response = pdf.to_response()?;
# Ok::<(), spatie_pdf::Error>(())
```

This will render the HTML and save it as a PDF file. You can also return the PDF as a response from your controller, [queue PDF generation](basic-usage/queued-pdf-generation.md), and [test your PDFs](basic-usage/testing-pdfs.md).

## We got badges

This package is not published yet. There are no release badges to show.
