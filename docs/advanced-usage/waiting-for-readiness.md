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

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let report = app::Report;
use serde_json::json;

pdf.view("pdf.report", json!({"report": report}))
    .wait_until_ready()
    .save("report.pdf").await?;
# fake.assert_saved(|pdf, path| path == "report.pdf" && pdf.request.options.readiness.as_ref().unwrap().expression == "window.pdfReady === true");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Using a custom expression

If you prefer your own readiness condition, pass any JavaScript expression that evaluates to a truthy value to `wait_for(expression, timeout)`.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
use serde_json::json;
use std::time::Duration;

pdf.view("pdf.report", json!({}))
    .wait_for("window.charts.every(chart => chart.rendered)", Duration::from_secs(30))
    .save("report.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.readiness.as_ref().unwrap().expression == "window.charts.every(chart => chart.rendered)");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Setting a timeout

By default the renderer waits up to 30 seconds. You can pass a custom timeout as the second argument.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
use serde_json::json;
use std::time::Duration;

pdf.view("pdf.report", json!({}))
    .wait_for("window.pdfReady === true", Duration::from_millis(5000))
    .save("report.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.request.options.readiness.as_ref().unwrap().timeout_ms == 5000);
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

A timeout returns an error, never an incomplete document.

## Driver support

Waiting for readiness requires a driver that can execute JavaScript. It is supported by Browsershot, Chrome, and Gotenberg.

The readiness expression is sent to Gotenberg as its `waitForExpression` field. The HTTP timeout includes room for rendering, but the server's own readiness limit still applies.

Calling a readiness method with DOMPDF, Cloudflare, or WeasyPrint returns an error.
