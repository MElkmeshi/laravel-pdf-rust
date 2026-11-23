---
title: Customizing Browsershot
weight: 2
---

When using the Browsershot driver, you can customize the underlying browser options. These options are not applied to unrelated drivers.

## Configuration-Based Customization

Use `PhpBridgeDriver::config` for executable paths, sandbox settings and the remote browser instance. The bridge supports `node_binary`, `npm_binary`, `include_path`, `chrome_path`, `node_modules_path`, `bin_path`, `temp_path`, `write_options_to_file`, `no_sandbox`, and `remote_instance` (`host` and `port`).

## Per-PDF Customization

Use `browser_options` to change Puppeteer's PDF options for one document. The closure runs immediately and stores serializable data, not a captured callback.

```rust
use spatie_pdf::{PdfBuilder, testing::{FakeDriver, PdfFake}};
use serde_json::json;

let fake = PdfFake::default();
PdfBuilder::new(FakeDriver).fake(&fake).html("Invoice")
    .browser_options(|options| {
        options.insert("printBackground".into(), json!(false));
        options.insert("preferCSSPageSize".into(), json!(true));
    })
    .save("invoice.pdf")?;
fake.assert_browser_options(|options| options.get("printBackground") == Some(&json!(false)));
# Ok::<(), spatie_pdf::Error>(())
```

## Advanced Browsershot Configuration

Arbitrary PHP callbacks are not sent across the process boundary. For a Browsershot method not exposed by the bridge, implement an application `PdfDriver`, or extend the reviewed bridge. Do not use shell interpolation or evaluate serialized executable code.

## Testing your Browsershot configuration

Use `PdfFake::assert_browser_options` to check per-document overrides without starting Chrome. Default-builder options are cloned into each PDF. The real bridge test runs against installed Browsershot, Puppeteer and Chromium.
