---
title: Protecting PDFs with a password
weight: 9
---

You can password-protect a generated PDF with the `encrypt` method. The PDF is encrypted with AES-256 in Rust after it is rendered, so no external binaries (such as `qpdf`) are required. No additional encryption package is needed.

Pass a user password to require it before the document can be opened.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::PdfEncryption;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .encrypt(PdfEncryption {
        user_password: "open-sesame".into(),
        owner_password: None,
        permissions: None,
    })
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.document.encryption.as_ref().unwrap().user_password == "open-sesame");
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Owner password and permissions

You can also set an owner password and restrict what readers may do with the document. The owner password grants full access (including changing the permissions), while the user password opens the document with the restrictions applied.

Permissions are passed as a list of `Permission` cases. Only the permissions you pass are granted. When you pass `None`, every permission is granted and the password only controls opening the document. An empty list grants none.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use spatie_pdf::{PdfEncryption, Permission};

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .encrypt(PdfEncryption {
        user_password: "open-sesame".into(),
        owner_password: Some("owner-secret".into()),
        permissions: Some(vec![Permission::Print, Permission::Copy]),
    })
    .save("/some/directory/invoice.pdf").await?;
# fake.assert_saved(|pdf, _| pdf.document.encryption.as_ref().unwrap().permissions == Some(vec![Permission::Print, Permission::Copy]));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The available permissions are `Print`, `Copy`, `Modify`, `Annotate`, `FillForms`, `Extract`, `Assemble`, and `PrintHighResolution`.

Links, the document tag tree, and metadata set with `meta` are preserved. Permissions are advisory; PDF readers decide whether to enforce them. If no owner password is supplied, the encrypter generates a random one.

> When you generate a protected PDF on the queue with `save_queued`, the passwords are stored in the queue payload until the job runs. Make sure your queue storage (database, Redis) is secured accordingly. Debug output omits the passwords, but serialization intentionally does not.

## Supported drivers

Encryption is applied as a post-processing step, so it works with any driver that produces a PDF supported by `lopdf`, including compressed object streams.

## Decrypting a PDF

You can decrypt a protected PDF with `decrypt_file` or `decrypt`. They accept a path to a PDF file or the raw PDF contents respectively, together with the user or owner password, and return the decrypted PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let directory = tempfile::tempdir()?;
# let path = directory.path().join("invoice.pdf");
# let contents = app::protected_pdf().await?;
# std::fs::write(&path, &contents)?;
use spatie_pdf::{decrypt, decrypt_file};

// Pass a path...
let decrypted = decrypt_file(&path, "open-sesame")?;
# assert!(!lopdf::Document::load_mem(&decrypted)?.is_encrypted());

// ...or the raw contents
let decrypted = decrypt(&contents, "open-sesame")?;
# assert!(!lopdf::Document::load_mem(&decrypted)?.is_encrypted());
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

When the password is incorrect, an error is returned, so you can handle a wrong password.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let directory = tempfile::tempdir()?;
# let path = directory.path().join("invoice.pdf");
# std::fs::write(&path, app::protected_pdf().await?)?;
# let password = "wrong-password";
use spatie_pdf::decrypt_file;

match decrypt_file(&path, password) {
    Ok(decrypted) => {
        // Use the decrypted PDF.
#       panic!("the wrong password must not decrypt: {} bytes", decrypted.len());
    }
    Err(error) => {
        // The password was incorrect, or the PDF could not be decrypted.
#       assert!(!error.to_string().is_empty());
    }
}
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

## Using a custom encrypter

The default encrypter handles AES-256 protection. If you want to use a different strategy (for example a `qpdf` binary or a commercial library), implement the `PdfEncrypter` contract and pass it to the default builder.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (mut pdf, _) = app::setup();
# struct MyEncrypter;
# impl spatie_pdf::PdfEncrypter for MyEncrypter {
# fn encrypt(&self, pdf: &[u8], encryption: &spatie_pdf::PdfEncryption) -> spatie_pdf::Result<Vec<u8>> { spatie_pdf::DefaultPdfEncrypter.encrypt(pdf, encryption) }
# fn decrypt(&self, pdf: &[u8], password: &str) -> spatie_pdf::Result<Vec<u8>> { spatie_pdf::DefaultPdfEncrypter.decrypt(pdf, password) }
# fn cache_identity(&self) -> String { "my-encrypter-v1".into() }
# }
pdf.defaults(pdf.builder().encrypter(MyEncrypter));
# assert!(pdf.html("Invoice").generate_pdf_content().await?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Here is the contract implementation. This version delegates to the default; replace its method bodies with your encryption strategy.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use spatie_pdf::{DefaultPdfEncrypter, PdfEncrypter, PdfEncryption, Result};

struct MyEncrypter;

impl PdfEncrypter for MyEncrypter {
    fn encrypt(&self, pdf: &[u8], encryption: &PdfEncryption) -> Result<Vec<u8>> {
        DefaultPdfEncrypter.encrypt(pdf, encryption)
    }

    fn decrypt(&self, pdf: &[u8], password: &str) -> Result<Vec<u8>> {
        DefaultPdfEncrypter.decrypt(pdf, password)
    }

    fn cache_identity(&self) -> String {
        "my-encrypter-v1".into()
    }
}
# let settings = PdfEncryption { user_password: "open-sesame".into(), owner_password: None, permissions: None };
# let encrypted = MyEncrypter.encrypt(&spatie_pdf::testing::dummy_pdf()?, &settings)?;
# assert!(MyEncrypter.decrypt(&encrypted, "open-sesame")?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Supply the same encrypter to the queue worker. Its `cache_identity` must change when its configuration changes the output.
