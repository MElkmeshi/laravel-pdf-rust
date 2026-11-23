---
title: Saving PDFs to disks
weight: 4
---

The application filesystem abstraction allows you to easily save files to any filesystem. PDF can save PDFs to any disk you have configured in your application.

Here's an example of saving a PDF to the `s3` disk. Pass the resolved disk adapter explicitly; the package does not reach into a global facade.

```rust,no_run
use spatie_laravel_contracts::{Disk, output::Visibility};
use spatie_pdf::{PdfBuilder, Result};

fn save_invoice(pdf: PdfBuilder, s3: &mut dyn Disk) -> Result<()> {
    pdf.disk("s3", Visibility::Private)
        .save_on_disk(s3, "invoice-april-2022.pdf")
}
```

Use `save(path)` for a local file. Use `Visibility::Public` only when that disk adapter implements public visibility. Metadata, encryption and caching apply to both methods.
