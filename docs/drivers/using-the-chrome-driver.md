---
title: Using the Chrome driver
weight: 5
---

The Chrome driver uses the DevTools protocol to generate PDFs directly from Rust. It is a good fit when you want a Chromium-based driver without bringing in Node.js or Puppeteer.

## Getting started

Make sure Chrome or Chromium is installed on the machine that generates the PDFs. The driver does not download a browser for you.

```rust,no_run
use spatie_pdf::{PdfBuilder, Format, drivers::{ChromeConfig, ChromeDriver}};

let driver = ChromeDriver::trusted_network(ChromeConfig {
    binary: "/usr/bin/chromium".into(),
    ..Default::default()
});
PdfBuilder::new(driver).html("<h1>Invoice</h1>")
    .format(Format::A4).save("invoice.pdf")?;
# Ok::<(), spatie_pdf::Error>(())
```

## Supported options

The Chrome driver supports format, custom paper size, margins, orientation, scale, page ranges, headers, footers and readiness. Current Chromium also supports tagged PDFs and document outlines through DevTools flags. Unsupported browser versions return an error instead of silently ignoring those flags.

## Configuration

`ChromeConfig` contains `binary`, `no_sandbox`, `startup_timeout`, `operation_timeout`, `flags` and `environment`. Timeouts use `Duration`. Each render creates a fresh temporary profile and closes the browser on success or error. Persistent user profiles are deliberately not shared between renders.

Keep `no_sandbox` false unless your already isolated worker cannot use Chromium's sandbox.

## Using Chrome for specific PDFs only

Register the driver on your factory with `register_driver("chrome", driver)`, then use `factory.driver("chrome")?` to start a builder with that driver. You can also call `set_driver` on an existing builder.

## Limitations

- Chrome can load URLs and local resources from supplied HTML. `trusted_network` is an explicit acknowledgement, not an SSRF filter. Run untrusted documents in an isolated worker with restricted filesystem and egress.
- Browser executable names are platform-specific. The default is `chromium` on `$PATH`; configure the path on macOS and Windows.
- Puppeteer-specific overrides are rejected. Use `ChromeConfig` for process configuration or the Browsershot driver for Puppeteer options.
