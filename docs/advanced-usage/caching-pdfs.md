---
title: Caching PDFs
weight: 6
---

Rendering a PDF with a Chromium based driver is relatively expensive. When the same document is generated repeatedly, you can cache the rendered result so identical renders are served from the cache instead of being generated again.

## Caching a render

Call `cache()` on the builder. The first render is generated and stored. Every subsequent render with identical input is served from the cache.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .cache()
    .name("invoice.pdf")
    .download()
    .to_response()?;
# fake.assert_responded_with_pdf(|pdf| pdf.download && pdf.document.name == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

Caching applies to every synchronous output method, including `save()`, `base64()`, returning the PDF as a response, and attaching it to a mail. Configure a cache store on your default builder as shown below. Cached bytes include metadata and encryption.

## Setting a lifetime

By default a cache entry lives for one day. Pass a lifetime to `cache_for` to use a different duration. It accepts a `Duration`.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use std::time::Duration;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .cache_for(Duration::from_secs(3600))
    .save("invoice.pdf")?;
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

A `SystemTime` works with `cache_until`, expiring the entry at that moment. Here, `end_of_day` is calculated by your application's date library.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
# let end_of_day = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .cache_until(end_of_day)
    .save("invoice.pdf")?;
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

You can express hours using `Duration::from_secs`:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;
use std::time::Duration;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .cache_for(Duration::from_secs(2 * 60 * 60))
    .save("invoice.pdf")?;
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

Use `cache_forever()` for no expiry. A zero duration expires immediately.

## Caching every PDF by default

If you want every PDF to be cached without calling `cache()` each time, turn on automatic caching in the config:

```rust
# let mut config = spatie_laravel_standin::JsonConfig::default();
use serde_json::json;
use spatie_laravel_contracts::Config;

config.set("pdf.cache.automatic", json!(true))?;
# assert_eq!(config.get("pdf.cache.automatic"), Some(json!(true)));
# Ok::<(), spatie_pdf::Error>(())
```

With caching enabled, calling `cache_for` or `cache_key` still works to override the lifetime or key for a specific PDF. To skip the cache for a single PDF, call `dont_cache()`.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let receipt = serde_json::json!({"id": 123});
use serde_json::json;

pdf.view("pdf.receipt", json!({"receipt": receipt}))
    .dont_cache()
    .name("receipt.pdf")
    .download()
    .to_response()?;
# fake.assert_responded_with_pdf(|pdf| pdf.download && pdf.document.name == "receipt.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

## How the cache key is determined

By default the cache key is derived from everything that influences the output: the rendered HTML, the header and footer, all formatting options, the metadata, and the encryption settings. Two renders that differ in any of these get separate cache entries, so you never accidentally serve the wrong PDF.

Rust also includes driver configuration, encrypter and custom processor identities. Names and response headers do not change PDF bytes and are not part of the automatic fingerprint.

If you want full control over the key, pass your own to `cache_key`. This is useful when you can describe a render with a stable identifier, such as an invoice id.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .cache_key(format!("invoice-{}", invoice.id))
    .save("invoice.pdf")?;
# fake.assert_saved(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

You are responsible for keeping an explicit key unique, including between tenants.

## Configuring the cache

The caching behaviour is configured in the `pdf.cache` section of the application config and on the default builder.

```rust
# let mut config = spatie_laravel_standin::JsonConfig::default();
use serde_json::json;
use spatie_laravel_contracts::Config;

config.set("pdf.cache", json!({
    "automatic": false,
    "ttl": 60 * 60 * 24,
}))?;
# assert_eq!(config.get("pdf.cache.ttl"), Some(json!(86400)));
# Ok::<(), spatie_pdf::Error>(())
```

- `automatic`: when `true`, every PDF is cached without calling `cache()`. Defaults to `false`.
- `ttl`: the default lifetime in seconds. Defaults to one day. Set it to `null` to cache forever.

The cache store and prefix are passed to `DefaultPdfCache` explicitly. Here, `store` is your application's `Arc<dyn Cache>`:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (mut pdf, _) = app::setup();
# let store = std::sync::Arc::new(spatie_laravel_standin::adapters::MemoryCache::default());
use spatie_pdf::DefaultPdfCache;

pdf.defaults(pdf.builder().cache_store(DefaultPdfCache {
    store,
    prefix: "laravel-pdf".into(),
}));
# assert!(pdf.html("Invoice").generate_pdf_content()?.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
```

Use a shared cache for multiple workers. Cache writes are not a distributed lock; simultaneous misses may both render.

## Customizing the caching behaviour

If you need to change how PDFs are keyed, stored, or expired, you can replace the entire caching implementation. Create a struct that implements the `PdfCache` contract.

```rust
use spatie_pdf::{DefaultPdfCache, PdfCache, Result};
use std::time::Duration;

struct MyPdfCache {
    inner: DefaultPdfCache,
}

impl PdfCache for MyPdfCache {
    fn remember(
        &self,
        fingerprint: &str,
        key: Option<&str>,
        ttl: Option<Duration>,
        generate: &mut dyn FnMut() -> Result<Vec<u8>>,
    ) -> Result<Vec<u8>> {
        self.inner.remember(fingerprint, key, ttl, generate)
    }
}
# let cache = MyPdfCache { inner: DefaultPdfCache { store: std::sync::Arc::new(spatie_laravel_standin::adapters::MemoryCache::default()), prefix: "pdf".into() } };
# let mut calls = 0;
# let mut generate = || { calls += 1; Ok(vec![1, 2, 3]) };
# assert_eq!(cache.remember("invoice", None, None, &mut generate)?, vec![1, 2, 3]);
# assert_eq!(cache.remember("invoice", None, None, &mut generate)?, vec![1, 2, 3]);
# assert_eq!(calls, 1);
# Ok::<(), spatie_pdf::Error>(())
```

This version delegates to the default; replace its method body with your caching strategy. Register an instance with `pdf.defaults(pdf.builder().cache_store(my_pdf_cache))`.

## Caching and `withBrowsershot()`

A closure passed to `browser_options` can change the output. In Rust it runs immediately and produces serializable options, so those options are included in the cache key. Unlike the PHP callback, it does not require an explicit key. You can still pass one:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
use serde_json::json;

pdf.view("pdf.invoice", json!({"invoice": invoice}))
    .browser_options(|options| {
        options.insert("scale".into(), json!(0.5));
    })
    .cache_key(format!("invoice-{}", invoice.id))
    .save("invoice.pdf")?;
# fake.assert_browser_options(|options| options.get("scale") == Some(&json!(0.5)));
# Ok::<(), spatie_pdf::Error>(())
```

Remote browser configuration belongs to the driver rather than `browser_options` and is also fingerprinted. Custom drivers and processors must provide a stable `cache_identity` covering their configuration.

## Caching and queued generation

Caching applies to PDFs generated synchronously. PDFs generated with [queued generation](../basic-usage/queued-pdf-generation.md) are not cached.
