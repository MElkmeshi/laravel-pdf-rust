---
title: Caching PDFs
weight: 6
---

Rendering a PDF with a Chromium based driver is relatively expensive. When the same document is generated repeatedly, you can cache the rendered result so identical renders are served from the cache instead of being generated again.

## Caching a render

Call `cache()` on the builder. The first render is generated and stored. Every subsequent render with identical input is served from the cache.

```rust
use spatie_pdf::{PdfBuilder, DefaultPdfCache, testing::FakeDriver};
use spatie_laravel_standin::adapters::MemoryCache;
use std::{sync::Arc, time::Duration};

let pdf = PdfBuilder::new(FakeDriver)
    .html("<h1>Invoice</h1>")
    .cache_store(DefaultPdfCache {
        store: Arc::new(MemoryCache::default()),
        prefix: "pdf".into(),
    })
    .cache_for(Duration::from_secs(3600));
let first = pdf.generate_pdf_content()?;
assert_eq!(first, pdf.generate_pdf_content()?);
# Ok::<(), spatie_pdf::Error>(())
```

Caching applies to every synchronous output method, including saving, base64, returning the PDF as a response, and attaching it to a mail. The cached bytes include metadata and encryption.

## Setting a lifetime

By default a cache entry lives for one day. Pass a `Duration` to `cache_for` to use a different duration. Use `cache_until(SystemTime)` to expire at a moment, or `cache_forever()` for no expiry. A zero duration expires immediately.

## Caching every PDF by default

Set `pdf.cache.automatic` to `true` in application configuration. The factory's default builder must have a cache store. Calling `cache_for` still overrides the lifetime. To skip the cache for a single PDF, call `dont_cache()`.

## How the cache key is determined

By default the cache key is derived from everything that influences the output: the rendered HTML, the header and footer, all formatting options, the metadata, encryption settings, driver configuration, encrypter, and custom processor identities. Two renders that differ in any of these get separate cache entries, so you never accidentally serve the wrong PDF.

If you want full control over the key, call `cache_key("invoice-123")`. You are responsible for keeping an explicit key unique, including between tenants. Names and response headers do not change PDF bytes and are not part of the automatic fingerprint.

## Configuring the cache

The caching behaviour is configured on the builder and in the `pdf.cache` configuration:

- `automatic`: when `true`, every PDF is cached without calling `cache()`. Defaults to `false`.
- `ttl`: the default lifetime in seconds. Defaults to one day. Set it to `null` to cache forever.
- The builder's `DefaultPdfCache` selects the application's cache adapter and key prefix explicitly.

The memory adapter is non-durable. Use a shared cache for multiple workers. Cache writes are not a distributed lock; simultaneous misses may both render.

## Customizing the caching behaviour

If you need to change how PDFs are keyed, stored, or expired, implement the `PdfCache` trait and supply it through `cache_store`.

## Caching and `withBrowsershot()`

Rust's `browser_options` closure runs immediately and produces serializable options. Unlike a captured PHP Browsershot callback, those options can be included in the fingerprint. PHP bridge configuration is also fingerprinted. Custom drivers and processors must provide a stable `cache_identity` covering their configuration.

## Caching and queued generation

Caching applies to PDFs generated synchronously. PDFs generated with [queued generation](../basic-usage/queued-pdf-generation.md) are not cached.
