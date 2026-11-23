---
title: Testing PDFs
weight: 7
---

In your test, you can use `PdfFake` to fake PDF generation. Because the PDF generation is faked, your tests will run much faster.

```rust
use spatie_pdf::{PdfBuilder, testing::{FakeDriver, PdfFake}};

let fake = PdfFake::default();
let pdf = PdfBuilder::new(FakeDriver).fake(&fake)
    .html("Your total for April is $10.00")
    .name("invoice.pdf");
pdf.save("invoice.pdf")?;
fake.assert_saved(|pdf, path| path == "invoice.pdf" && pdf.document.name == "invoice.pdf");
fake.assert_see(&["Your total for April is $10.00"]);
fake.assert_dont_see("Unpaid");
# Ok::<(), spatie_pdf::Error>(())
```

## Faked PDF contents

While faking, nothing is rendered: no Chrome is started, and no request is made to a remote PDF service. Methods that hand you the raw bytes of a PDF, such as `base64()` and `generate_pdf_content()`, and mail attachments created with `to_mail_attachment()`, return a tiny valid PDF with a single blank page. That way, code that writes those bytes to disk, encodes them, or hands them to a PDF parser keeps working in your tests.

Fake saves and queue calls are recorded without writing a file or touching the queue. Views still render through the supplied `ViewRenderer`. Inject a renderer fixture in application tests.

## assertSaved

You can use `assert_saved` to assert that a PDF was saved with specific properties. Pass a callable that receives a `RecordedPdf` and path. If the callable returns `true`, the assertion will pass.

## assertRespondedWithPdf

Use `assert_responded_with_pdf` to make sure a PDF was generated and returned as a response. Inspect `record.download`, `record.document`, and the resolved HTML on `record.request`.

### Asserting metadata

You can assert that a PDF was generated with specific metadata by inspecting `record.document.metadata`.

## assertBrowsershot

Use `assert_browser_options` to verify serializable browser option customization without starting Chrome. It also honors options configured on the default builder.

## Simple assertion methods

Beside the methods listed above, there are a few simple assertion methods that can be used to assert that a PDF was generated. The assertions will pass if any of the generated PDFs match the assertion.

If your code generates multiple PDFs, it's better to use `assert_saved`.

### assertViewIs

Use `fake.assert_view_is("pdf.invoice")` to assert that a PDF was generated using a specific view.

### assertSee

Use `fake.assert_see(&["April", "$10.00"])` to assert all strings are present in one recorded document. Headers and footers are included.

### assertViewHas

Use `fake.assert_view_has("invoice", &expected_json)` to assert a view-data value.

### assertSaved

Use `fake.assert_saved(|_, path| path == "invoice.pdf")` to check the destination.

## Queued PDF assertions

### assertQueued

Use `fake.assert_queued(|pdf, path| path == "invoice.pdf" && pdf.request.html.contains("Total"))`.

### assertNotQueued

Use `fake.assert_not_queued()` or inspect `fake.records()` to exclude one path.

## Real engine tests

Run `cargo test --locked --test rendering -- --ignored` with Chromium, WeasyPrint, PHP engines, Puppeteer and `pdftotext` installed. Set `CHROME_PATH`, `PDF_PHP_AUTOLOAD` and `PDF_NODE_MODULES` to the absolute paths. Set `PDF_CHROME_NO_SANDBOX=1` only in an already isolated worker that cannot use the sandbox.

The ordinary test suite starts local HTTP fixtures for Cloudflare and Gotenberg request mapping. It does not contact paid services. AWS Lambda and live Cloudflare need credentials; these are not claimed as verified by the local suite.
