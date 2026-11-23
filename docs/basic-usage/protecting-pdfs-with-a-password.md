---
title: Protecting PDFs with a password
weight: 9
---

You can password-protect a generated PDF with the `encrypt` method. The PDF is encrypted with AES-256 in Rust after it is rendered, so no external binaries (such as `qpdf`) are required.

Pass a user password to require it before the document can be opened.

```rust
use spatie_pdf::{PdfBuilder, PdfEncryption, Permission, decrypt, testing::FakeDriver};

let protected = PdfBuilder::new(FakeDriver)
    .encrypt(PdfEncryption {
        user_password: "open-sesame".into(),
        owner_password: Some("owner-secret".into()),
        permissions: Some(vec![Permission::Print, Permission::Copy]),
    })
    .generate_pdf_content()?;
let decrypted = decrypt(&protected, "open-sesame")?;
assert!(decrypted.starts_with(b"%PDF-"));
assert!(decrypt(&protected, "wrong-password").is_err());
# Ok::<(), spatie_pdf::Error>(())
```

## Owner password and permissions

You can also set an owner password and restrict what readers may do with the document. The owner password grants full access (including changing the permissions), while the user password opens the document with the restrictions applied.

Permissions are passed as a list of `Permission` cases. Only the permissions you pass are granted. When you pass `None`, every permission is granted and the password only controls opening the document. An empty list grants none.

The available permissions are `Print`, `Copy`, `Modify`, `Annotate`, `FillForms`, `Extract`, `Assemble`, and `PrintHighResolution`. Permissions are advisory; PDF readers decide whether to enforce them. If no owner password is supplied, the encrypter generates a random one.

Links, the document tag tree, and metadata set with `meta` are preserved.

> When you generate a protected PDF on the queue, the passwords are stored in the queue payload until the job runs. Make sure your queue storage is secured accordingly. Debug output omits the passwords, but serialization intentionally does not.

## Supported drivers

Encryption is applied as a post-processing step, so it works with any driver that produces a PDF supported by `lopdf`, including compressed object streams. This is broader than the PHP default encrypter. See [PARITY.md](../../PARITY.md).

## Decrypting a PDF

Use `decrypt(&bytes, password)` for contents or `decrypt_file(path, password)` for a file. Both return the decrypted bytes. A wrong password returns an error.

## Using a custom encrypter

The default encrypter handles AES-256 protection. If you want to use a different strategy, implement `PdfEncrypter` and pass it to `builder.encrypter(...)`. Supply the same encrypter to the queue worker. Its `cache_identity` must change when its configuration changes the output.
