---
title: Creating PDFs
weight: 1
---

This package can be used to create PDFs from HTML. In an application the easiest way to generate some HTML is to use a view.

Here's an example where we are going to create a PDF from a view.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
use serde_json::json;

pdf.view("pdf.invoice", json!({}))
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_view_is("pdf.invoice");
# fake.assert_saved(|_, path| path == "/some/directory/invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

As a second parameter, you can pass data that will be made available in the view. You might use that to pass an invoice to the view.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_view_has("invoice", &json!(invoice));
# fake.assert_saved(|_, path| path == "/some/directory/invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

You can also create a PDF from a string of HTML using the `html` method.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
pdf.html("<h1>Hello world!!</h1>")
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_see(&["Hello world!!"]);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

In these examples, `pdf` is your application's configured `PdfFactory`, with a driver supplied during [setup](../installation-setup.md). The framework renders MiniJinja templates from `resources/views` inside its application context. The application owns the templates and values such as `invoice`. `json!({})` passes no view data. Rust examples use `?` to return errors to the caller.

## Using JavaScript

When using a browser-based driver (Browsershot, Cloudflare, Gotenberg or Chrome), the JavaScript in your HTML will be executed when the PDF is created. You could use this to have a JavaScript charting library render a chart. The DOMPDF and WeasyPrint drivers do not support JavaScript execution.

```html
<div id="target"></div>
<script>
    document.getElementById('target').innerHTML = 'hello';
</script>
```

The text `hello` will be visible in the PDF. For asynchronous work, [wait for readiness](../advanced-usage/waiting-for-readiness.md).

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let path_to_pdf = "invoice.pdf";
use serde_json::json;

pdf.view("your-view", json!({})).save(path_to_pdf).await?;
# fake.assert_view_is("your-view");
# fake.assert_saved(|_, path| path == path_to_pdf);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```
