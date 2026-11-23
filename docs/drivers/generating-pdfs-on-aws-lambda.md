---
title: Generating PDFs on AWS Lambda
weight: 5
---

Generating PDFs locally can be resource intensive. If you're having to generate a lot of PDFs, or having troubles to install the necessary dependencies on your server, you may want to consider using AWS Lambda to generate your PDFs.

The PHP package uses these two packages in the host application:

- [hammerstone/sidecar](https://hammerstone.dev/sidecar/docs/main/overview): this allows you to execute AWS Lambda functions from your application.
- [wnx/sidecar-browsershot](https://github.com/stefanzweifel/sidecar-browsershot): this contains a version of Browsershot that can run on AWS Lambda via Sidecar.

Select `PhpEngine::Lambda` to call `BrowsershotLambda` through the bridge. It requires an application autoloader that also boots the host's Sidecar configuration and service container. A plain Composer autoloader is not enough for applications that use facades.

```rust,no_run
use spatie_pdf::{PdfBuilder, drivers::{PhpBridgeDriver, PhpEngine}};

PdfBuilder::new(PhpBridgeDriver::new(PhpEngine::Lambda, "/app/bootstrap/pdf-sidecar.php"))
    .html("<h1>Invoice</h1>")
    .save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

If you want to create all PDFs in your app on Lambda, use that driver on your factory's default builder.

No AWS infrastructure is created by this package. This path has not been verified against a live AWS account. A native AWS invocation driver can implement `PdfDriver` when the application's deployment contract is available.
