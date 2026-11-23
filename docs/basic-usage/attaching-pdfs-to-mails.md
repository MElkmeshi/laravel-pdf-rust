---
title: Attaching PDFs to mails
weight: 5
---

A `PdfBuilder` instance implements the application's `Attachable` contract. This means you can pass a PDF to a mail adapter without first having to save it to disk.

```rust
use spatie_pdf::{PdfBuilder, testing::FakeDriver};

let attachment = PdfBuilder::new(FakeDriver)
    .html("<h1>Your invoice</h1>")
    .name("invoice.pdf")
    .to_mail_attachment()?;
assert_eq!(attachment.name, "invoice.pdf");
assert_eq!(attachment.mime, "application/pdf");
assert!(attachment.bytes.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
```

The filename of the attachment is taken from the PDF's `name()`. The MIME type is set to `application/pdf`.

Generation is eager when `to_mail_attachment()` is called. The application mailer owns delivery and retries.
