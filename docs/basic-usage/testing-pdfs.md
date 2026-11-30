---
title: Testing PDFs
weight: 7
---

In your test, you can use `PdfFake` to fake PDF generation. Because the PDF generation is faked, your tests will run much faster.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use spatie_pdf::testing::PdfFake;

let fake = PdfFake::default();
pdf.defaults(pdf.builder().fake(&fake));
# fake.assert_not_queued();
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Faked PDF contents

While faking, nothing is rendered: no Chrome is started, and no request is made to a remote PDF service. Methods that hand you the raw bytes of a PDF, such as `base64()` and `generate_pdf_content()`, and mail attachments created with `to_mail_attachment()`, return a tiny valid PDF with a single blank page. That way, code that writes those bytes to disk, encodes them, or hands them to a PDF parser keeps working in your tests.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use serde_json::json;
use spatie_pdf::testing::PdfFake;

let fake = PdfFake::default();
pdf.defaults(pdf.builder().fake(&fake));

let content = pdf.view("invoice", json!({})).generate_pdf_content().await?;

// %PDF-1.7 ... a valid, blank, single page PDF
# let document = lopdf::Document::load_mem(&content)?;
# assert_eq!(document.get_pages().len(), 1);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

PDFs whose content you generate this way are recorded like any other faked PDF, so the view, text and browser-option assertions will take them into account. Views still render through the real MiniJinja engine in an application context; fake saves and queue calls do not write files or touch the queue.

## assertSaved

You can use the `assert_saved` method to assert that a PDF was saved with specific properties. You should pass it a callable which receives a `RecordedPdf` and a path. If the callable returns `true`, the assertion will pass.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.html("Your total for April is $10.00").name("invoice.pdf").save("invoice.pdf").await?;
fake.assert_saved(|pdf, _| {
    pdf.document.name == "invoice.pdf"
        && pdf.request.html.contains("Your total for April is $10.00")
});
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

If you want to assert that a PDF was saved to a specific path, use the path passed as the second parameter of the callable.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let storage_path = std::path::Path::new("storage");
# pdf.html("Invoice").save(storage_path.join("invoices/invoice.pdf")).await?;
fake.assert_saved(|_, path| {
    std::path::Path::new(path) == storage_path.join("invoices/invoice.pdf")
});
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## assertRespondedWithPdf

The `assert_responded_with_pdf` method can be used to assert that a PDF was generated and returned as a response.

Imagine you have a route `download-invoice` whose handler returns this response:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
use serde_json::json;

let response = pdf.view("pdf.invoice", json!({}))
    .name("invoice-for-april-2022.pdf")
    .download()
    .to_response().await?;
# assert_eq!(response.status(), 200);
# fake.assert_responded_with_pdf(|pdf| pdf.download);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

In your test for this route you can use `assert_responded_with_pdf` to make sure that a PDF was generated and returned as a download. You can even make assertions on the content of the PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
use serde_json::json;

let response = pdf.view("pdf.invoice", json!({}))
    .name("invoice-for-april-2022.pdf")
    .download()
    .to_response().await?;
assert_eq!(response.status(), 200);

fake.assert_responded_with_pdf(|pdf| {
    pdf.document.name == "invoice-for-april-2022.pdf"
        && pdf.download
        && pdf.request.html.contains("Your total for April is $10.00")
});
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Use your application's HTTP test client to request `download-invoice` in place of calling the builder directly. The package supplies the PDF response and assertions, not a router or an HTTP test client.

### Asserting metadata

You can assert that a PDF was generated with specific metadata by inspecting the `document.metadata` property on the recorded PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.html("Invoice").meta(spatie_pdf::PdfMetadata { title: Some("Invoice #123".into()), author: Some("Acme Corp".into()), ..Default::default() }).save("invoice.pdf").await?;
fake.assert_saved(|pdf, _| {
    pdf.document.metadata.as_ref().is_some_and(|metadata| {
        metadata.title.as_deref() == Some("Invoice #123")
            && metadata.author.as_deref() == Some("Acme Corp")
    })
});
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## assertBrowsershot

When you customize the underlying browser options with [`browser_options`](../drivers/customizing-browsershot.md), you can use the `assert_browser_options` method to verify that customization, without actually starting Chrome.

The closure you pass receives the serializable browser options. If the closure returns `true`, the assertion passes. The assertion runs against every saved PDF and PDF response that was faked. It also checks other faked output operations.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let target_path = "invoice.pdf";
use serde_json::json;

pdf.view("invoice", json!({}))
    .browser_options(|options| {
        options.insert("scale".into(), json!(0.5));
    })
    .save(target_path).await?;

fake.assert_browser_options(|options| options.get("scale") == Some(&json!(0.5)));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The Rust bridge does not expose a Browsershot object. Remote browser configuration belongs to `PhpBridgeDriver::config`, rather than per-PDF options; see [customizing Browsershot](../drivers/customizing-browsershot.md).

`assert_browser_options` also honors configuration set on the default builder. Options registered via `PdfFactory::defaults` are carried over when you attach a fake, so they are passed to your assertion.

## Simple assertion methods

Beside the methods listed above, there are a few simple assertion methods that can be used to assert that a PDF was generated. They are meant to test code that generated a single PDF. The assertions will pass if any of the generated PDFs match the assertion.

If your code generates multiple PDFs, it's better to use the `assert_saved` method.

### assertViewIs

You can use the `assert_view_is` method to assert that a PDF was generated using a specific view.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.view("pdf.invoice", serde_json::json!({})).save("invoice.pdf").await?;
fake.assert_view_is("pdf.invoice");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

### assertSee

You can use the `assert_see` method to assert that a PDF was generated that contains a given string.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.view("pdf.invoice", serde_json::json!({})).save("invoice.pdf").await?;
fake.assert_see(&["Your total for April is $10.00"]);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

You can pass an array of strings to assert that all of them are present in the PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.view("pdf.invoice", serde_json::json!({})).save("invoice.pdf").await?;
fake.assert_see(&[
    "Your total for April is $10.00",
    "Your total for May is $20.00",
]);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

### assertViewHas

You can assert that a PDF was generated that was passed a specific key in its view data by inspecting the recorded view.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.view("pdf.invoice", serde_json::json!({"invoice": app::Invoice::factory().create()})).save("invoice.pdf").await?;
assert!(fake.records().iter().any(|pdf| {
    pdf.document.view.as_ref().is_some_and(|view| view.data.get("invoice").is_some())
}));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Use `assert_view_has` to pass the expected value as well.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
# pdf.view("pdf.invoice", serde_json::json!({"invoice": invoice})).save("invoice.pdf").await?;
use serde_json::json;

fake.assert_view_has("invoice", &json!(invoice));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

### assertSaved

You can use the `assert_saved` method to assert that a PDF was saved to the specified path.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let storage_path = std::path::Path::new("storage");
# pdf.html("Invoice").save(storage_path.join("invoices/invoice.pdf")).await?;
fake.assert_saved(|_, path| {
    std::path::Path::new(path) == storage_path.join("invoices/invoice.pdf")
});
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Queued PDF assertions

### assertQueued

You can use the `assert_queued` method to assert that a PDF was queued for generation. It accepts a callable.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.html("Total").save_queued("default", "invoice.pdf").await?;
fake.assert_queued(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

With a callable for more detailed assertions:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# pdf.html("Total").save_queued("default", "invoice.pdf").await?;
fake.assert_queued(|pdf, path| {
    path == "invoice.pdf" && pdf.request.html.contains("Total")
});
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

### assertNotQueued

You can use `assert_not_queued` to assert that no PDFs were queued, or inspect the records to assert that a specific path was not queued.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let fake = spatie_pdf::testing::PdfFake::default();
// Assert nothing was queued
fake.assert_not_queued();

// Assert a specific path was not queued
assert!(!fake.records().iter().any(|pdf| {
    pdf.operation == spatie_pdf::testing::Operation::Queued("other.pdf".into())
}));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```
