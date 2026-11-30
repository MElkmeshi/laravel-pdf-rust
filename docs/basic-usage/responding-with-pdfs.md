---
title: Responding with PDFs
weight: 2
---

In a controller, you can create and return a PDF using your application's `PdfFactory`. The controller stores the factory as `self.pdf`; `Invoice` is your application model.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# use app::Invoice;
use serde_json::json;
use laravel::http::Response;
use spatie_pdf::{PdfFactory, Result};

struct DownloadInvoiceController {
    pdf: PdfFactory,
}

impl DownloadInvoiceController {
    async fn invoke(&self, invoice: Invoice) -> Result<Response> {
        self.pdf.view("pdf.invoice", json!({"invoice": invoice}))
            .name("invoice-2023-04-10.pdf")
            .to_response().await
    }
}
# let (pdf, fake) = app::setup();
# let response = DownloadInvoiceController { pdf }.invoke(Invoice::factory().create()).await?;
# assert_eq!(response.status(), 200);
# fake.assert_responded_with_pdf(|pdf| !pdf.download && pdf.document.name == "invoice-2023-04-10.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

By default, the PDF will be inlined in the browser. This means that the PDF will be displayed in the browser if the browser supports it. If the user tries to download the PDF, it will be named "invoice-2023-04-10.pdf". We recommend that you always name your PDFs.

If you want to force the PDF to be downloaded, you can use the `download()` method before `to_response()`.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# use app::Invoice;
use serde_json::json;
use laravel::http::Response;
use spatie_pdf::{PdfFactory, Result};

struct DownloadInvoiceController {
    pdf: PdfFactory,
}

impl DownloadInvoiceController {
    async fn invoke(&self, invoice: Invoice) -> Result<Response> {
        self.pdf.view("pdf.invoice", json!({"invoice": invoice}))
            .name("invoice-2023-04-10.pdf")
            .download()
            .to_response().await
    }
}
# let (pdf, fake) = app::setup();
# let response = DownloadInvoiceController { pdf }.invoke(Invoice::factory().create()).await?;
# assert_eq!(response.status(), 200);
# fake.assert_responded_with_pdf(|pdf| pdf.download && pdf.document.name == "invoice-2023-04-10.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The result is a real `laravel::http::Response`, accepted directly by framework routes. Custom headers use a typed `http::HeaderMap`; filenames are safely encoded for `Content-Disposition`.
