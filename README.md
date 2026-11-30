# Create PDFs in Laravel apps

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-pdf-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-pdf-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

Create PDFs from HTML and application views. You can use any CSS you want, and it will be rendered by the driver you choose.

## Support us

[<img src="https://spatie.be/github-ad-image/spatie-pdf.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/spatie-pdf)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.99 or newer, edition 2024. This package is not published on crates.io. Use a Git dependency:

```toml
[dependencies]
spatie-laravel-pdf = { git = "https://github.com/spatie/laravel-pdf-rust" }
```

The package depends on `laravel-rust` 0.1.0, imported as `laravel`, with MiniJinja enabled. Run `cargo build --locked` or `./.agents/setup` to prepare the quality tools too. The Cargo package has `publish = false`.

## Usage

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf").await?;
# fake.assert_view_is("pdfs.invoice");
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Here, `pdf` is your application's configured `PdfFactory`, and `invoice` is your application's model.

Views render through the framework's MiniJinja engine in an application context. Output methods are async and require a Tokio runtime. They return framework HTTP responses and mail attachments, save through storage disks, and dispatch a registered typed queue job. Register `service_provider(factory)` in web and worker applications to bind the configured factory. The provider uses `spatie-laravel-package-tools` and reads a typed `PdfConfig` section from the environment before application overrides.

Select an application-owned generation job with `PdfBuilder::job::<YourJob>()` on the factory's default builder. Its native queue, retry, timeout, and failure options remain available. Use `enqueue(path)` to retain its queue defaults, or `on_connection` and `on_queue` to override dispatch destinations. See [queued PDF generation](docs/basic-usage/queued-pdf-generation.md).

There is no Blade parser. Use `.html` templates with Jinja syntax. Disk visibility comes from framework disk configuration, not a per-write flag. The cache requires a finite TTL, so `cache_forever` is no longer available. Mail delivery uses the framework's supported transports, not a package SMTP adapter.

Start with [installation and setup](docs/installation-setup.md), [creating PDFs](docs/basic-usage/creating-pdfs.md), and [configuration](docs/drivers/configuration.md).

## Testing

Run `./scripts/check` for formatting, strict Clippy, tests, executable Markdown, rustdoc, documentation checks, and `cargo audit`. Run `./scripts/check-msrv` on Rust 1.99.

### Renderer tests

The `Real framework / Chromium` CI job renders an actual MiniJinja invoice through HTTP responses, framework disk saves, sync dispatch, and serialized job execution, then checks PDF text and pages. It also verifies local, disk, and queued PNG saves. Locally, install Chromium and `pdftotext`, then run `cargo test --test rendering real_framework -- --ignored`.

Other external engine tests in `tests/rendering.rs` are opt-in. Run `cargo test --test rendering -- --ignored` after installing Chromium, WeasyPrint, `pdftotext`, and the PHP engine dependencies. The PHP tests read `PDF_PHP_AUTOLOAD` and `PDF_NODE_MODULES`; set them to your application's Composer autoloader and Node modules directory. `CHROME_PATH` selects a Chromium binary for the native Chrome tests. The Browsershot test uses `/usr/bin/chromium`. Set `PDF_CHROME_NO_SANDBOX` only if your already isolated worker cannot run the browser sandbox.

Markdown examples run with `cargo test --doc`. Hidden rustdoc lines provide application fixtures and assertions. External renderer examples use a PDF fake for output operations, not live services. Configuration examples construct the driver. Encryption and decryption examples process PDF bytes. Live cloud credentials, PHP engines, production mail delivery, and remote storage require separate deployment checks.

Do not use a browser renderer on untrusted HTML or an unrestricted production network.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/laravel-pdf-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](LICENSE.md).
