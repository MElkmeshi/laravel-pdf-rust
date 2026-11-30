---
title: Caching PDFs
weight: 6
---

`DefaultPdfCache` uses the real framework cache `Repository`. Select a configured store in an application context, then pass it to the builder. A cache lookup failure is returned to the caller rather than silently generating an uncached PDF.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use spatie_pdf::{DefaultPdfCache, PdfBuilder, testing::FakeDriver};
use std::time::Duration;

let pdf = PdfBuilder::new(FakeDriver).html("<h1>Invoice 391</h1>")
    .cache_store(DefaultPdfCache {
        store: laravel::cache::store("memory")?,
        prefix: "pdf".into(),
    })
    .cache_for(Duration::from_secs(3600));
let bytes = pdf.generate_pdf_content().await?;
# assert_eq!(pdf.generate_pdf_content().await?, bytes);
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Use a shared store for multiple workers; `memory` is application-local. The default TTL from `cache()` is one day. `cache_for` accepts a `Duration`, `cache_until` accepts a `SystemTime`, and zero TTL never retains the value. The framework requires a finite TTL, so the old `cache_forever` method is removed rather than approximated with a large timeout.

Cache keys include rendered body, header/footer, options, metadata, encryption settings, and driver/encrypter/post-processor identities. Names and response headers do not affect PDF bytes. `cache_key` overrides the fingerprint, so include tenant and version identifiers yourself. `dont_cache` bypasses the cache.

Configure automatic caching on the factory's default builder before service registration. There is no string-keyed `pdf.cache` config namespace or package `PdfCache` stand-in contract. Custom storage drivers belong to the framework's cache extension API. Cache misses are not distributed locks. Queued generation is not cached.
