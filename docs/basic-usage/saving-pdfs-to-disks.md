---
title: Saving PDFs to disks
weight: 4
---

Use `disk(name).save(path).await` to resolve a configured framework disk. Paths are relative to its root. An unknown disk or invalid path returns an error; the package never silently falls back to a local file.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use spatie_pdf::{PdfBuilder, testing::FakeDriver};

let pdf = PdfBuilder::new(FakeDriver).html("<h1>Invoice</h1>");
pdf.clone().disk("local").save("invoices/391.pdf").await?;
let disk = laravel::storage::disk("local")?;
let contents = disk.get("invoices/391.pdf").await?;
# assert!(contents.starts_with(b"%PDF-"));
pdf.save_on_disk(&disk, "invoices/392.pdf").await?;
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Without `disk`, `save` writes a local filesystem path. Configure public/private visibility on the framework's `LocalDisk` or remote disk, not on the PDF builder. Metadata, encryption, and enabled caching apply to both save methods. S3 requires the consuming application's framework `s3` feature and credentials.

## Saving a PNG

With the Chrome, Browsershot, or Lambda driver, a `.png` extension selects a browser screenshot instead of PDF output. This also works with disk saves and queued generation:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (factory, fake) = app::setup();
# let pdf = factory.html("<h1>Invoice 391</h1>");
pdf.clone().save("invoice.png").await?;
pdf.disk("local").enqueue("invoices/391.png").await?;
# fake.assert_saved(|_, path| path == "invoice.png");
# fake.assert_queued(|_, path| path == "invoices/391.png");
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

PNG output does not support PDF metadata, encryption, post-processors, or caching. Disable automatic PDF caching with `dont_cache()` before saving a PNG. Other drivers return an unsupported-operation error rather than writing PDF bytes into an image file. PDF page dimensions, headers, and footers do not control the browser screenshot.
