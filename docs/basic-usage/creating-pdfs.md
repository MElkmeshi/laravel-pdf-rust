---
title: Creating PDFs
weight: 1
---

This package can be used to create PDFs from HTML. In an application the easiest way to generate some HTML is to use a view.

Here's an example where we are going to create a PDF from a view. Supply your application's `ViewRenderer`; the package does not implement a template language.

```rust,no_run
use serde_json::{Value, json};
use spatie_laravel_contracts::output::ViewRenderer;
use spatie_pdf::{PdfBuilder, drivers::{ChromeConfig, ChromeDriver}};

struct Views;
impl ViewRenderer for Views {
    fn render(&self, name: &str, data: &Value) -> spatie_laravel_contracts::Result<String> {
        // Delegate to your application's template engine.
        Ok(format!("<h1>{}: {}</h1>", name, data["invoice"]["number"]))
    }
}

PdfBuilder::new(ChromeDriver::trusted_network(ChromeConfig::default()))
    .views(Views)
    .view("pdf.invoice", json!({"invoice": {"number": 123}}))
    .save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

As a second parameter, you can pass data that will be made available in the view. You might use that to pass an invoice to the view.

You can also create a PDF from a string of HTML using `html("<h1>Hello world!!</h1>")`.

## Using JavaScript

When using a browser-based driver (Browsershot, Cloudflare, Gotenberg or Chrome), the JavaScript in your HTML will be executed when the PDF is created. You could use this to have a JavaScript charting library render a chart. The DOMPDF and WeasyPrint drivers do not support JavaScript execution.

```html
<div id="target"></div>
<script>
    document.getElementById('target').innerHTML = 'hello';
</script>
```

The text `hello` will be visible in the PDF. For asynchronous work, [wait for readiness](../advanced-usage/waiting-for-readiness.md).
