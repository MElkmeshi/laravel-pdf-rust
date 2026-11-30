---
title: Generating PDFs on AWS Lambda
weight: 5
---

Generating PDFs locally can be resource intensive. If you're having to generate a lot of PDFs, or having troubles to install the necessary dependencies on your server, you may want to consider using AWS Lambda to generate your PDFs.

In order to generate PDFs on AWS Lambda, you must install these two packages in the PHP host application:

- [hammerstone/sidecar](https://hammerstone.dev/sidecar/docs/main/overview): this allows you to execute AWS Lambda functions from your application.
- [wnx/sidecar-browsershot](https://github.com/stefanzweifel/sidecar-browsershot): this contains a version of Browsershot that can run on AWS Lambda via Sidecar.

Select `PhpEngine::Lambda` to call `BrowsershotLambda` through the bridge. It requires an application autoloader that also boots the host's Sidecar configuration and service container. A plain Composer autoloader is not enough for applications that use facades.

With these two packages installed, you can generate PDFs on AWS Lambda like this:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let data = serde_json::json!({"invoice": app::Invoice::factory().create()});
use spatie_pdf::drivers::{PhpBridgeDriver, PhpEngine};

pdf.view("pdf.invoice", data)
    .set_driver(PhpBridgeDriver::new(PhpEngine::Lambda, "/app/bootstrap/pdf-sidecar.php"))
    .save("invoice.pdf").await?;
# fake.assert_view_is("pdf.invoice");
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

If you want to create all PDFs in your app on Lambda, you can [set it as a default](../basic-usage/setting-defaults.md) like this:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use spatie_pdf::drivers::{PhpBridgeDriver, PhpEngine};

pdf.defaults(pdf.builder().set_driver(
    PhpBridgeDriver::new(PhpEngine::Lambda, "/app/bootstrap/pdf-sidecar.php"),
));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

No AWS infrastructure is created by this package. A native AWS invocation driver can implement `PdfDriver` when the application's deployment contract is available.
