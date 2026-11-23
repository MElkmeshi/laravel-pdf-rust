---
title: Responding with PDFs
weight: 2
---

In a controller, you can create and return a PDF by using the `pdf()` helper function.

```rust,no_run
use spatie_pdf::{pdf, drivers::{ChromeConfig, ChromeDriver}};

let response = pdf(ChromeDriver::trusted_network(ChromeConfig::default()))
    .html("<h1>Invoice #123</h1>")
    .name("invoice-2023-04-10.pdf")
    .to_response()?;
# Ok::<(), spatie_pdf::Error>(())
```

By default, the PDF will be inlined in the browser. This means that the PDF will be displayed in the browser if the browser supports it. If the user tries to download the PDF, it will be named "invoice-2023-04-10.pdf". We recommend that you always name your PDFs.

If you want to force the PDF to be downloaded, you can use the `download()` method before `to_response()`.

The result is an `http::Response<Vec<u8>>`. Applications can also accept the framework `Responsable` trait. Custom headers use a typed `http::HeaderMap`; filenames are safely encoded for `Content-Disposition`.
