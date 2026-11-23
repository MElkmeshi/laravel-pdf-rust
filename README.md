# PDF

Create PDFs from HTML and application views. You can use any CSS you want, and it will be rendered by the driver you choose.

```rust
use spatie_pdf::{PdfBuilder, Format, testing::{FakeDriver, PdfFake}};

let fake = PdfFake::default();
let pdf = PdfBuilder::new(FakeDriver)
    .fake(&fake)
    .html("<h1>Hello world!!</h1>")
    .format(Format::A4)
    .name("invoice")
    .download();
let response = pdf.to_response()?;
assert_eq!(response.headers()["content-type"], "application/pdf");
assert!(response.body().starts_with(b"%PDF-"));
fake.assert_responded_with_pdf(|pdf| pdf.download);
# Ok::<(), spatie_pdf::Error>(())
```

This is an unpublished Rust 2024 package with MSRV 1.89. It uses provisional, replaceable application contracts. It does not claim compatibility with an unreleased framework.

The repository is self-contained. `framework/` includes the extended contracts and development runtime; no sibling checkout is required. From the repository root, run `cargo build --locked` or `./.agents/setup` to prepare the quality tools too. All crates have `publish = false`.

Start with [installation and setup](docs/installation-setup.md), [creating PDFs](docs/basic-usage/creating-pdfs.md), and the [parity inventory](PARITY.md).

Run `./scripts/check` for formatting, strict Clippy, tests, executable Markdown, rustdoc, documentation checks, and `cargo audit`. Run `./scripts/check-msrv` on Rust 1.89. External engine tests are opt-in; see [testing](docs/basic-usage/testing-pdfs.md).

Nothing here is published. Do not use a browser renderer on untrusted HTML or an unrestricted production network.
