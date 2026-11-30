---
title: Extending with Macros
weight: 4
---

Rust extension traits let you add methods to `PdfBuilder`. This allows you to extend the PDF builder with your own custom methods. There is no process-global macro registry.

## Adding macros

You can add an extension trait in your application:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use spatie_pdf::PdfBuilder;

trait InvoicePdf {
    fn with_custom_header(self, title: &str) -> Self;
}
impl InvoicePdf for PdfBuilder {
    fn with_custom_header(self, title: &str) -> Self {
        self.header_html(format!("<h1>{title}</h1>"))
    }
}

# let pdf = PdfBuilder::new(spatie_pdf::testing::FakeDriver).with_custom_header("Invoice #123");
# assert!(pdf.contains("Invoice #123")?);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Using macros

Once you've added an extension trait, you can use it just like any other method on `PdfBuilder`.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# trait InvoicePdf { fn with_custom_header(self, title: &str) -> Self; }
# impl InvoicePdf for spatie_pdf::PdfBuilder { fn with_custom_header(self, title: &str) -> Self { self.header_html(format!("<h1>{title}</h1>")) } }
use serde_json::json;

pdf.view("invoice", json!({}))
    .with_custom_header("Invoice #123")
    .save("invoice.pdf").await?;
# fake.assert_see(&["Invoice #123"]);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Only interpolate trusted HTML; escape application data in the view layer.

Extension traits are particularly useful for:

- Adding organization-specific formatting options
- Creating reusable PDF components
- Standardizing your PDF outputs across your application
