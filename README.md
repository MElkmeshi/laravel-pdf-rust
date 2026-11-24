# Create PDFs in Laravel apps

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/laravel-pdf-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/laravel-pdf-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](LICENSE.md)

Create PDFs from HTML and application views. You can use any CSS you want, and it will be rendered by the driver you choose.

## Support us

[<img src="https://spatie.be/github-ad-image/spatie-pdf.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/spatie-pdf)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.89 or newer, edition 2024. This private package is not published on crates.io. Use a local path dependency:

```toml
[dependencies]
spatie-pdf = { path = "../laravel-pdf-rust" }
```

The repository is self-contained. `framework/` includes the extended contracts and development runtime; no sibling checkout is required. From the repository root, run `cargo build --locked` or `./.agents/setup` to prepare the quality tools too. All crates have `publish = false`.

## Usage

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save("invoice.pdf")?;
# fake.assert_view_is("pdfs.invoice");
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

Here, `pdf` is your application's configured `PdfFactory`, and `invoice` is your application's model.

This is an unpublished Rust 2024 package with MSRV 1.89. It uses provisional, replaceable application contracts. It does not claim compatibility with an unreleased framework.

Start with [installation and setup](docs/installation-setup.md), [creating PDFs](docs/basic-usage/creating-pdfs.md), and the [parity inventory](PARITY.md).

## Testing

Run `./scripts/check` for formatting, strict Clippy, tests, executable Markdown, rustdoc, documentation checks, and `cargo audit`. Run `./scripts/check-msrv` on Rust 1.89.

### Renderer tests

External engine tests in `tests/rendering.rs` are opt-in. Run `cargo test --test rendering -- --ignored` after installing Chromium, WeasyPrint, `pdftotext`, and the PHP engine dependencies. The PHP tests read `PDF_PHP_AUTOLOAD` and `PDF_NODE_MODULES`; set them to your application's Composer autoloader and Node modules directory. `CHROME_PATH` selects a Chromium binary for the native Chrome tests. The Browsershot test uses `/usr/bin/chromium`. Set `PDF_CHROME_NO_SANDBOX` only if your already isolated worker cannot run the browser sandbox.

Markdown examples run with `cargo test --doc`. Hidden rustdoc lines provide application fixtures and assertions without wrapping the visible examples in invented helper functions. External renderer examples use a PDF fake for output operations, not live services. Configuration examples construct the real driver. Encryption and decryption examples process real PDF bytes. See [PARITY.md](PARITY.md) for which external engines have been verified.

Nothing here is published. Do not use a browser renderer on untrusted HTML or an unrestricted production network.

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
