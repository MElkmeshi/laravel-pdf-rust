---
title: Customizing Browsershot
weight: 2
---

When using the Browsershot driver, you can customize the underlying [Browsershot](https://spatie.be/docs/browsershot) PDF options. This is only applicable when using the `browsershot` driver.

## Configuration-Based Customization

For settings that apply to all PDFs in your application, use the [configuration](configuration.md) to set defaults. This is especially useful for binary paths.

Use `PhpBridgeDriver::config` for executable paths, sandbox settings and the remote browser instance. The bridge supports `node_binary`, `npm_binary`, `include_path`, `chrome_path`, `node_modules_path`, `bin_path`, `temp_path`, `write_options_to_file`, `no_sandbox`, and `remote_instance` (`host` and `port`).

## Per-PDF Customization

You can customize the browser options for individual PDFs by calling the `browser_options` method. This method accepts a closure that receives the options as its only argument.

Here's an example of how you can set Browsershot's scale option:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let target_path = "test.pdf";
use serde_json::json;

pdf.view("test", json!({}))
    .browser_options(|options| {
        options.insert("scale".into(), json!(0.5));
    })
    .save(target_path)?;
# fake.assert_browser_options(|options| options.get("scale") == Some(&json!(0.5)));
# Ok::<(), spatie_pdf::Error>(())
```

The options override the mapped PDF defaults, allowing you to modify or override PDF settings on a per-PDF basis. The closure runs immediately and stores serializable data, not a captured callback.

## Advanced Browsershot Configuration

PHP's `withBrowsershot` also accepts arbitrary method calls, such as disabling web security and allowing file access from files. These flags are commonly needed when your PDF templates reference local assets (CSS, images, fonts) or when you need to bypass CORS restrictions during PDF generation. Without these flags, Chrome might block access to local resources, causing missing styles or images in your PDFs.

Arbitrary PHP callbacks and process flags are not sent across the Rust bridge. For a Browsershot method not exposed by the bridge, implement an application `PdfDriver`, or extend the reviewed bridge. Do not use shell interpolation or evaluate serialized executable code. Treat disabled browser security as a worker-isolation decision, not a per-request default.

## Testing your Browsershot configuration

When faking PDF generation in your tests, you can assert that your `browser_options` configuration was applied using the `assert_browser_options` method. Head over to [Testing PDFs](../basic-usage/testing-pdfs.md) to learn more. Default-builder options are cloned into each PDF.
