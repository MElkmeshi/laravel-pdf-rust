---
title: Configuration
weight: 1
---

PDF supports configuration-based customization, allowing you to set default options that apply to all PDF generation in your application.

## Publishing the Configuration File

Configuration is application-owned data, not a generated PHP file. There is no vendor-publish command. Register `PdfServiceProvider` with your application to merge the `pdf` namespace and bind an application-local `PdfFactory`.

## Selecting a Driver

The `pdf.driver` option determines which PDF generation backend to use:

```rust
# let mut config = spatie_laravel_standin::JsonConfig::default();
use serde_json::json;
use spatie_laravel_contracts::Config;

config.set("pdf.driver", json!("browsershot"))?;
# assert_eq!(config.get("pdf.driver"), Some(json!("browsershot")));
# Ok::<(), spatie_pdf::Error>(())
```

Register the names you want to use on your factory: `browsershot`, `chrome`, `cloudflare`, `dompdf`, `gotenberg`, `weasyprint`, or a custom driver name. By default `pdf.driver` is `null`, which retains your factory's explicitly supplied default builder. An unknown driver name is an error.

## Browsershot Configuration

Configure paths to Node.js, npm, Chrome, and other binaries used by the Browsershot driver:

```rust
use serde_json::json;
use spatie_pdf::drivers::{PhpBridgeDriver, PhpEngine};

let mut driver = PhpBridgeDriver::new(PhpEngine::Browsershot, "/app/vendor/autoload.php");
driver.config = json!({
    "node_binary": "/usr/local/bin/node",
    "npm_binary": "/usr/local/bin/npm",
    "include_path": "/usr/local/bin",
    "chrome_path": "/usr/bin/google-chrome-stable",
    "node_modules_path": "/app/node_modules",
    "bin_path": "/app/vendor/spatie/browsershot/bin/browser.cjs",
    "temp_path": "/app/storage/tmp",
    "write_options_to_file": true,
    "no_sandbox": false,
});
# assert_eq!(driver.config["write_options_to_file"], true);
```

## Cloudflare Configuration

Configure the Cloudflare Browser Rendering API credentials:

```rust
# let account_id = "your-account-id";
# let api_token = "your-api-token";
use spatie_pdf::drivers::CloudflareDriver;

let driver = CloudflareDriver::new(account_id, api_token)?;
# use spatie_pdf::drivers::PdfDriver;
# assert!(!driver.cache_identity().contains(api_token));
# Ok::<(), spatie_pdf::Error>(())
```

The driver stores credentials privately, does not follow redirects, and omits remote response bodies from errors.

## Chrome Configuration

Configure the Chrome driver options:

```rust
use spatie_pdf::drivers::ChromeConfig;
use std::time::Duration;

let config = ChromeConfig {
    binary: "/usr/bin/google-chrome-stable".into(),
    no_sandbox: false,
    startup_timeout: Duration::from_secs(30),
    operation_timeout: Duration::from_millis(5000),
    flags: vec![],
    environment: Default::default(),
};
# assert!(!config.no_sandbox);
# assert_eq!(config.startup_timeout.as_secs(), 30);
```

- **binary**: Path to the Chrome or Chromium executable. Defaults to `chromium` on `$PATH`, rather than auto-discovery.
- **no_sandbox**: Disables Chrome's sandbox. Keep this false unless your already isolated worker cannot use Chromium's sandbox.
- **startup_timeout**: Maximum time to wait for Chrome to start.
- **operation_timeout**: Maximum time to wait for Chrome operations, including setting HTML and generating PDF output.
- **flags**: Additional Chrome command-line flags.
- **environment**: Environment variables passed to the Chrome process.

Timeouts use `Duration`. A fresh profile is used for every render rather than a shared `user_data_dir`. There is no separate HTML-loading timeout. See [the Chrome driver](using-the-chrome-driver.md) for defaults.

## Gotenberg Configuration

Configure the Gotenberg API URL:

```rust
use spatie_pdf::drivers::GotenbergDriver;

let driver = GotenbergDriver::new("http://localhost:3000");
# use spatie_pdf::drivers::PdfDriver;
# assert!(!driver.cache_identity().is_empty());
```

Use `basic_auth` if the service requires it. Set `timeout` and `max_bytes` to your deployment's limits.

## WeasyPrint Configuration

Configure the WeasyPrint driver options:

```rust
use spatie_pdf::drivers::WeasyPrintDriver;
use std::time::Duration;

let driver = WeasyPrintDriver {
    binary: "weasyprint".into(),
    timeout: Duration::from_secs(10),
    ..Default::default()
};
# assert_eq!(driver.timeout.as_secs(), 10);
```

- **binary**: Path to the WeasyPrint binary. Defaults to `weasyprint` (found via `$PATH`).
- **timeout**: Maximum time for PDF generation. Defaults to 30 seconds in Rust, rather than PHP's 10.

Additional arguments can be passed through the driver's `arguments` field.

## DOMPDF Configuration

Configure the DOMPDF driver options:

```rust
use serde_json::json;
use spatie_pdf::drivers::{PhpBridgeDriver, PhpEngine};

let mut driver = PhpBridgeDriver::new(PhpEngine::Dompdf, "/app/vendor/autoload.php");
driver.config = json!({
    "is_remote_enabled": false,
    "chroot": "/app/public",
});
# assert_eq!(driver.config["chroot"], "/app/public");
```

- **is_remote_enabled**: Set to `true` to allow DOMPDF to fetch external resources (images, CSS) via URLs.
- **chroot**: The base path for local file access. Defaults to DOMPDF's built-in setting.

Remote loading is disabled by default. You can also configure `font_dir` and `font_cache`; see [the DOMPDF driver](using-the-dompdf-driver.md).

## Environment Variables

You can use environment variables to configure PDF generation. Read them in your application's configuration layer and pass typed values to the drivers. The library does not silently read credentials or change process-global environment variables.

## Runtime Driver Switching

You can switch drivers on a per-PDF basis using the `driver` method:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (mut pdf, fake) = app::setup();
# pdf.register_driver("cloudflare", spatie_pdf::drivers::CloudflareDriver::new("your-account-id", "your-api-token")?);
# let data = serde_json::json!({"invoice": app::Invoice::factory().create()});
// Use the Cloudflare driver for this specific PDF
pdf.driver("cloudflare")?
    .view("invoice", data.clone())
    .save("invoice.pdf")?;

// Use the default driver from config
pdf.view("invoice", data)
    .save("invoice.pdf")?;
# assert_eq!(fake.records().len(), 2);
# fake.assert_view_is("invoice");
# Ok::<(), spatie_pdf::Error>(())
```

Select a registered driver before calling `view`, or call `set_driver(driver)` on an existing builder. Builder options and factory defaults are retained when switching drivers. Unsupported settings return errors where checked by the adapter.

## Overriding Browsershot Configuration

When using the Browsershot driver, PDF option defaults can be overridden on a per-PDF basis using the `browser_options()` method:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

// This PDF will use the configuration defaults plus the scale override
pdf.view("invoice", json!({"invoice": invoice}))
    .browser_options(|options| {
        options.insert("scale".into(), json!(0.8));
    })
    .save("invoice.pdf")?;
# fake.assert_browser_options(|options| options.get("scale") == Some(&json!(0.8)));
# Ok::<(), spatie_pdf::Error>(())
```

These options override mapped PDF defaults. They are serialized and included in cache fingerprints and queue payloads. Application-wide bridge configuration belongs to the driver and must match between producer and worker.
