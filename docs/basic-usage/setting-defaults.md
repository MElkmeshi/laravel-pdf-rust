---
title: Setting defaults
weight: 8
---

You can set the default options for every PDF by configuring the default builder on your `PdfFactory`.

Typically, you would do this in the `boot` method of a service provider.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
use serde_json::json;
use spatie_pdf::Format;

pdf.defaults(pdf.builder()
    .header_view("pdf.header", json!({}))
    .format(Format::A3));
# assert_eq!(pdf.builder().document.options.format, Some(Format::A3));
# assert_eq!(pdf.builder().document.header_view.unwrap().name, "pdf.header");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

With this code, every PDF generated through this factory will have the `pdf.header` view as header and will be rendered in A3 format.

Of course, you can still override these defaults when generating a PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, fake) = app::setup();
# pdf.defaults(pdf.builder().format(spatie_pdf::Format::A3));
use spatie_pdf::Format;

pdf.html("<h1>Hello world</h1>").save("my-a3-pdf.pdf").await?;

pdf.html("<h1>Hello world</h1>")
    .format(Format::A4)
    .save("my-a4-pdf.pdf").await?;
# fake.assert_saved(|pdf, path| path == "my-a3-pdf.pdf" && pdf.document.options.format == Some(Format::A3));
# fake.assert_saved(|pdf, path| path == "my-a4-pdf.pdf" && pdf.document.options.format == Some(Format::A4));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Each builder owns a clone of its defaults. Defaults are application-local, never process-global.
