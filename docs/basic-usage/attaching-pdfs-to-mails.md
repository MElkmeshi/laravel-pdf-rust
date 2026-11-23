---
title: Attaching PDFs to mails
weight: 5
---

A `PdfBuilder` instance implements the application's `Attachable` contract. This means you can pass a PDF to the `attach` method of a mailable or notification, without first having to save it to disk. Convert the builder to an attachment with `to_mail_attachment()`.

Here's an example of a notification that attaches a generated invoice PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# use app::{Invoice, MailMessage, Notifiable};
# struct InvoiceNotification { pdf: spatie_pdf::PdfFactory, invoice: Invoice }
use serde_json::json;
use spatie_pdf::Result;

impl InvoiceNotification {
    fn to_mail(&self, notifiable: &Notifiable) -> Result<MailMessage> {
#       let _ = notifiable;
        let pdf = self.pdf.view("pdfs.invoice", json!({"invoice": self.invoice}))
            .name("invoice.pdf");

        Ok(MailMessage::new()
            .subject("Your invoice")
            .line("Please find your invoice attached.")
            .attach(pdf.to_mail_attachment()?))
    }
}
# let (pdf, _) = app::setup();
# let message = InvoiceNotification { pdf, invoice: Invoice::factory().create() }.to_mail(&Notifiable)?;
# assert_eq!(message.subject, "Your invoice");
# assert_eq!(message.line, "Please find your invoice attached.");
# assert_eq!(message.attachments[0].name, "invoice.pdf");
# assert_eq!(message.attachments[0].mime, "application/pdf");
# Ok::<(), spatie_pdf::Error>(())
```

The filename of the attachment is taken from the PDF's `name()`. The MIME type is set to `application/pdf`.

`MailMessage`, `Notifiable` and `Invoice` belong to your application; the package supplies the attachment, not a mail transport. The notification stores the configured factory as `self.pdf`.

You can also use it in a mailable.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# use app::Invoice;
use serde_json::json;
use spatie_laravel_contracts::output::Attachment;
use spatie_pdf::{PdfFactory, Result};

struct InvoiceMail {
    invoice: Invoice,
    pdf: PdfFactory,
}

impl InvoiceMail {
    fn attachments(&self) -> Result<Vec<Attachment>> {
        Ok(vec![
            self.pdf.view("pdfs.invoice", json!({"invoice": self.invoice}))
                .name("invoice.pdf")
                .to_mail_attachment()?,
        ])
    }
}
# let (pdf, _) = app::setup();
# let attachments = InvoiceMail { pdf, invoice: Invoice::factory().create() }.attachments()?;
# assert_eq!(attachments[0].name, "invoice.pdf");
# assert!(attachments[0].bytes.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
```

Generation is eager when `to_mail_attachment()` is called. The application mailer owns delivery and retries.
