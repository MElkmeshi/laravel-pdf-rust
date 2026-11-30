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
