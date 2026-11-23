---
title: Configuration
weight: 1
---

PDF supports configuration-based customization, allowing you to set default options that apply to all PDF generation in your application.

## Publishing the Configuration File

Configuration is application-owned data, not a generated PHP file. The service provider merges the `pdf` namespace and binds a runtime-local `PdfFactory`.

## Selecting a Driver

Set `pdf.driver` to a driver registered on your factory. By default this setting is `null`, which retains your factory's explicitly supplied default builder. An unknown driver name is an error.

```rust
use spatie_pdf::{PdfBuilder, PdfFactory, PdfServiceProvider, testing::FakeDriver};
use spatie_laravel_contracts::{Config, Runtime, resolve};
use spatie_laravel_standin::{Application, JsonConfig};
use serde_json::json;

let mut config = JsonConfig::default();
config.set("pdf.driver", json!("test"))?;
let mut factory = PdfFactory::new(PdfBuilder::new(FakeDriver));
factory.register_driver("test", FakeDriver);
let app = Application::boot(config, &[&PdfServiceProvider { factory }])?;
let pdf = resolve::<PdfFactory>(app.container())?;
assert!(pdf.html("Invoice").generate_pdf_content()?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
```

## Browsershot Configuration

Configure a `PhpBridgeDriver` with `PhpEngine::Browsershot`. See [customizing Browsershot](customizing-browsershot.md).

## Cloudflare Configuration

Construct `CloudflareDriver` with account ID and token. The driver stores credentials privately, does not follow redirects, and omits remote response bodies from errors.

## Chrome Configuration

Use `ChromeConfig` for binary path, sandbox, startup and operation timeouts, additional flags, and environment variables. A fresh profile is used for every render.

## Gotenberg Configuration

Construct `GotenbergDriver` with a base URL. Use `basic_auth` if the service requires it. Set `timeout` and `max_bytes` to your deployment's limits.

## WeasyPrint Configuration

Configure the binary, timeout, and additional arguments on `WeasyPrintDriver`.

## DOMPDF Configuration

Configure `is_remote_enabled`, `chroot`, `font_dir` and `font_cache` on the PHP bridge. Remote loading is disabled by default.

## Environment Variables

Read environment variables in your application's configuration layer and pass typed values to the drivers. The library does not silently read credentials or change process-global environment variables.

## Runtime Driver Switching

Call `factory.driver("name")?` or `builder.set_driver(driver)`. Builder options and factory defaults are retained when switching drivers. Unsupported settings return errors where checked by the adapter.

## Overriding Browsershot Configuration

Per-document `browser_options` override mapped PDF options. They are serialized and included in cache fingerprints and queue payloads. Application-wide bridge configuration belongs to the driver and must match between producer and worker.
