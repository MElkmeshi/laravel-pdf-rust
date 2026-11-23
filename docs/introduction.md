---
title: Introduction
weight: 1
---

This package provides a simple way to create PDFs in Rust apps. It uses a driver-based architecture, so you can choose between different PDF generation backends:

- **Browsershot**: Uses [Chromium](https://www.chromium.org/chromium-projects/) via [Browsershot](https://spatie.be/docs/browsershot) to generate PDFs from HTML. Requires the PHP bridge, Node.js and a Chrome/Chromium binary.
- **Gotenberg**: Uses [Gotenberg](https://gotenberg.dev), an open-source Docker-based API with headless Chromium. Great for containerized and microservice environments.
- **Cloudflare**: Uses [Cloudflare's Browser Run API](https://developers.cloudflare.com/browser-run/) to generate PDFs with a simple HTTP call. No Node.js or Chrome binary needed. This driver was inspired by [a suggestion from Dries Vints](https://x.com/driesvints/status/2016131972477632850).
- **WeasyPrint**: Uses [WeasyPrint](https://doc.courtbouillon.org/weasyprint/stable/) for Python-based PDF generation with excellent CSS Paged Media support. Requires the WeasyPrint binary.
- **DOMPDF**: Uses [dompdf/dompdf](https://github.com/dompdf/dompdf) through the PHP bridge. No Node.js or Docker needed.
- **Chrome**: Talks directly to a local Chrome or Chromium binary. No Node.js or PHP needed.

The Browsershot, Gotenberg, Cloudflare, and Chrome drivers support modern CSS features like grid and flexbox, or even a framework like Tailwind, to create beautiful PDFs. The WeasyPrint driver supports CSS Paged Media, making it a strong choice for documents with repeating headers/footers and page counters. The DOMPDF driver supports CSS 2.1 and some CSS 3 properties, making it ideal for simpler PDFs that don't need advanced layout features.

Here's a quick example:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf")?;
# fake.assert_view_is("pdfs.invoice");
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

This will render the view `pdfs.invoice` with the given data and save it as a PDF file. Here, `pdf` is your application's configured `PdfFactory`; see [creating PDFs](basic-usage/creating-pdfs.md).

You can also return the PDF as a response from your controller:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# use app::Invoice;
use serde_json::json;
use spatie_laravel_contracts::output::Response;
use spatie_pdf::{Format, PdfFactory, Result};

struct DownloadInvoiceController {
    pdf: PdfFactory,
}

impl DownloadInvoiceController {
    fn invoke(&self, invoice: Invoice) -> Result<Response> {
        self.pdf.view("pdfs.invoice", json!({"invoice": invoice}))
            .format(Format::A4)
            .name("your-invoice.pdf")
            .to_response()
    }
}
# let (pdf, fake) = app::setup();
# let response = DownloadInvoiceController { pdf }.invoke(Invoice::factory().create())?;
# assert_eq!(response.status(), 200);
# fake.assert_responded_with_pdf(|pdf| pdf.document.name == "your-invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

You can also queue PDF generation for background processing:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, _) = app::setup();
# let invoice = app::Invoice::factory().create();
# let user = "user@example.com";
# let mut queue = spatie_laravel_standin::adapters::MemoryQueue::default();
use serde_json::json;
use spatie_laravel_contracts::Job;
use spatie_pdf::Format;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .queued("invoice.pdf")?
    .then(Job {
        name: "invoice.mail".into(),
        payload: json!({"path": "invoice.pdf", "user": user}),
    })
    .dispatch(&mut queue, "default")?;
# use spatie_laravel_contracts::Queue;
# let job = queue.pop("default")?.unwrap();
# let job: spatie_pdf::GeneratePdfJob = serde_json::from_value(job.payload)?;
# assert_eq!(job.then_jobs[0].payload["path"], "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

The application's worker sends the invoice mail when it handles the named follow-up job. [Queued generation](basic-usage/queued-pdf-generation.md) uses serializable job data instead of captured callbacks.

You can also test your PDFs:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# use app::Invoice;
# let (mut pdf, _) = app::setup();
use serde_json::json;
use spatie_pdf::testing::PdfFake;

let fake = PdfFake::default();
pdf.defaults(pdf.builder().fake(&fake));

let invoice = Invoice::factory().create();

let response = pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .to_response()?;
assert_eq!(response.status(), 200);

fake.assert_responded_with_pdf(|pdf| pdf.request.html.contains("test"));
# Ok::<(), spatie_pdf::Error>(())
```

`Invoice` is your application's model. In an HTTP integration test, make the request to `download-invoice` in place of calling the response builder directly. The package supplies the PDF response and assertions, not a router or an HTTP test client.

## We got badges

This package is not published yet. There are no release badges to show.
