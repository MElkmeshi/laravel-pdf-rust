---
title: Saving PDFs to disks
weight: 4
---

The application filesystem abstraction allows you to easily save files to any filesystem.

PDF can save PDFs to any disk you have configured in your application. To do so, just use `disk()` and pass it the name of your configured disk. Pass the resolved disk adapter explicitly to `save_on_disk`; the package does not reach into a global facade.

Here's an example of saving a PDF to the `s3` disk.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let mut s3 = spatie_laravel_standin::adapters::MemoryDisk::default();
use serde_json::json;
use spatie_laravel_contracts::output::Visibility;

pdf.view("invoice", json!({}))
    .disk("s3", Visibility::Private)
    .save_on_disk(&mut s3, "invoice-april-2022.pdf")?;
# fake.assert_view_is("invoice");
# fake.assert_saved(|_, path| path == "invoice-april-2022.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

Use `save(path)` for a local file. Use `Visibility::Public` only when that disk adapter implements public visibility. Metadata, encryption and caching apply to both methods.
