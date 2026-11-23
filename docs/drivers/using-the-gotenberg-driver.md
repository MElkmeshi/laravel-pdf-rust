---
title: Using the Gotenberg driver
weight: 5
---

The Gotenberg driver uses [Gotenberg](https://gotenberg.dev), an open-source Docker-based API for PDF generation. It runs headless Chromium in a separate service, so you don't need Node.js or a Chrome binary on your application server.

## Getting started

Start a Gotenberg 8 instance and pass its URL to the driver. Configure network access and authentication in your deployment.

```rust,no_run
use spatie_pdf::{PdfBuilder, Format, drivers::GotenbergDriver};

let driver = GotenbergDriver::new("http://localhost:3000")
    .basic_auth("application", "configured-password");
PdfBuilder::new(driver).html("<h1>Invoice</h1>")
    .format(Format::A4).save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

## Supported options

The Gotenberg driver supports format, custom dimensions, margins, orientation, scale, page ranges, tagged PDFs, document outlines, headers and footers. It posts real multipart files named `index.html`, `header.html`, and `footer.html` to `/forms/chromium/convert/html`.

## Waiting for readiness

Use `wait_until_ready()` or `wait_for(expression, timeout)`. The readiness expression is sent as `waitForExpression`. The HTTP timeout has at least the requested timeout plus five seconds of headroom. Configure the service's API timeout to allow enough time too.

## Headers and footers

Headers and footers are separate Chromium documents. They do not inherit CSS from the main HTML. Set their font size explicitly and leave enough space in the top and bottom margins. The page-number helpers work in the footer.

The adapter has a 60-second HTTP timeout and 64 MiB response limit by default. Redirects are not followed. The normal suite verifies multipart requests and error handling against a local service fixture; a deployed Gotenberg server is a separate integration check.
