---
title: Extending with Macros
weight: 4
---

Rust extension traits let you extend the PDF builder with your own custom methods. There is no process-global macro registry.

## Adding macros

You can add an extension trait in your application:

```rust
use spatie_pdf::{PdfBuilder, testing::FakeDriver};

trait InvoicePdf {
    fn with_custom_header(self, title: &str) -> Self;
}
impl InvoicePdf for PdfBuilder {
    fn with_custom_header(self, title: &str) -> Self {
        // Only interpolate trusted HTML; escape application data in the view layer.
        self.header_html(format!("<h1>{title}</h1>"))
    }
}

let pdf = PdfBuilder::new(FakeDriver).with_custom_header("Invoice #123");
assert!(pdf.contains("Invoice #123")?);
# Ok::<(), spatie_pdf::Error>(())
```

## Using macros

Once you've imported the extension trait, you can use it just like any other method on `PdfBuilder`.

Extension traits are particularly useful for:

- Adding organization-specific formatting options
- Creating reusable PDF components
- Standardizing your PDF outputs across your application
