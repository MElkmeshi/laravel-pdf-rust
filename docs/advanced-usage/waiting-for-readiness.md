---
title: Waiting for readiness
weight: 5
---

When you render JavaScript heavy views (charts, maps, web fonts, or content loaded asynchronously), the PDF can be captured before everything has finished rendering. The result is an empty chart or a missing font.

Instead of guessing with arbitrary delays, you can wait for an explicit readiness signal. Set a flag in your view once everything is done, and the PDF will only be captured after that flag becomes true.

## Signalling readiness from your view

In your view, set `window.pdfReady` to `true` once the page is ready to be captured.

```html
<canvas id="chart"></canvas>
<script>
    renderChart('#chart').then(() => {
        window.pdfReady = true;
    });
</script>
```

## Waiting for the flag

Call `wait_until_ready()` on the builder. The PDF will be captured only after `window.pdfReady === true`.

```rust,no_run
use spatie_pdf::{PdfBuilder, drivers::{ChromeConfig, ChromeDriver}};
use std::time::Duration;

PdfBuilder::new(ChromeDriver::trusted_network(ChromeConfig::default()))
    .html("<script>window.pdfReady = true;</script><h1>Report</h1>")
    .wait_until_ready()
    .save("report.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

## Using a custom expression

If you prefer your own readiness condition, pass any JavaScript expression that evaluates to a truthy value to `wait_for(expression, timeout)`.

## Setting a timeout

By default the renderer waits up to 30 seconds. Use `wait_for("window.pdfReady === true", Duration::from_secs(5))` for a custom timeout. A timeout returns an error, never an incomplete document. This intentionally fixes the PHP native Chrome driver's silent timeout.

## Driver support

Waiting for readiness requires a driver that can execute JavaScript. It is supported by Browsershot, Chrome, and Gotenberg.

When using Gotenberg, the readiness expression is passed as its `waitForExpression` field. The HTTP timeout includes room for rendering, but the server's own readiness limit still applies.

Calling a readiness method with DOMPDF, Cloudflare, or WeasyPrint returns an error.
