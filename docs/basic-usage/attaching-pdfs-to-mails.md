---
title: Attaching PDFs to mails
weight: 5
---

`to_mail_attachment().await` generates the PDF eagerly and returns a real `laravel::mail::Attachment`. Its filename comes from `name`, with `application/pdf` as its MIME type.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use laravel::mail::{self, Message};
use spatie_pdf::{PdfBuilder, testing::FakeDriver};

let attachment = PdfBuilder::new(FakeDriver).html("<h1>Invoice 391</h1>")
    .name("invoice-391.pdf").to_mail_attachment().await?;
let message = Message::new().subject("Your invoice")
    .html("Please find your invoice attached.").attach(attachment);
let email = mail::render(message)?;
# assert_eq!(email.attachments()[0].file_name(), "invoice-391.pdf");
# assert_eq!(email.attachments()[0].mime_type(), "application/pdf");
# assert!(email.attachments()[0].bytes().await?.starts_with(b"%PDF-"));
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Send the message with `mail::to(recipient).send(message).await?`, or use a framework mailable. Delivery and retries belong to the framework. Version 0.1.0 supports Resend, SES, and custom transports, but has no built-in SMTP transport. No mail transport is simulated by this package.
