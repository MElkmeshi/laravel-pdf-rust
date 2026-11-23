# Parity with spatie/laravel-pdf

Reference: `spatie/laravel-pdf` at `a89a85bae9fab30eb713a77c96fccefed080626b` (v2 documentation). This package is unpublished. It targets provisional application contracts, not a released framework API. Full deployment parity is not yet verified.

## Feature inventory

| PHP feature | Rust API | Status |
| --- | --- | --- |
| `Pdf`, `pdf()`, default builder | `PdfFactory`, `PdfBuilder`, `pdf(driver)` | Implemented; explicit dependency injection instead of a global facade |
| HTML, view, header/footer HTML and views | `html`, `view`, `header_html`, `header_view`, `footer_html`, `footer_view`, `views` | Implemented; application supplies `ViewRenderer` |
| Named drivers and custom drivers | `register_driver`, `driver`, `set_driver`, `PdfDriver` | Implemented |
| Formats, custom size, margins, orientation | `Format`, `Unit`, `paper_size`, `margins`, `landscape`, `portrait`, `orientation` | Implemented |
| Scale, page ranges, tags, outline | `scale`, `page_ranges`, `tagged`, `document_outline` | Implemented where supported by engine; see driver table |
| JavaScript readiness | `wait_until_ready`, `wait_for(expression, Duration)` | Chrome, Browsershot, Gotenberg; Cloudflare/DOMPDF/WeasyPrint reject it |
| Metadata | `meta(PdfMetadata)` | All six PHP metadata fields; Unicode strings; raw PDF creation-date string |
| Password protection and permissions | `encrypt(PdfEncryption)`, `Permission`, `PdfEncrypter` | AES-256, revision 6; user and owner passwords; all eight permission flags |
| Decrypt path or bytes | `decrypt_file`, `decrypt` | Explicit inputs instead of guessing whether a string is a path |
| Save, base64, HTTP, mail, disks | `save`, `base64`, `to_response`, `to_mail_attachment`, `save_on_disk` | Implemented, including metadata and encryption on every output |
| Synchronous caching | `PdfCache`, `DefaultPdfCache`, `cache`, `cache_for`, `cache_until`, `cache_forever`, `cache_key`, `dont_cache` | Implemented, including automatic factory configuration |
| Queue, connection, queue name, callbacks | `queued`, `save_queued`, `GeneratePdfJob::{dispatch,handle,then,catch,completed,failed}` | Implemented as serializable jobs; application's worker owns execution/retries |
| Macros, conditionals | Rust extension traits, `when`, `unless` | Idiomatic equivalent, no runtime monkey-patching |
| Page break, page counters, inline images | `PAGE_BREAK`, `PAGE_NUMBER`, `TOTAL_PAGES`, `inlined_image` | HTML helpers; application loads image bytes explicitly |
| Fakes and assertions | `PdfFake`, `FakeDriver`, `RecordedPdf` | Saves, responses, queues, views/data/text, browser options; valid blank PDF bytes |
| Config publishing, package discovery, Boost | explicit `PdfServiceProvider` registration and application config | No Artisan/vendor-publish or PHP Boost runtime integration |

## Renderers

| Engine | Adapter | Verification and limitations |
| --- | --- | --- |
| Chrome | Native DevTools WebSocket, no PHP or Node | Real Chromium tested: JS, readiness success/timeout, counters, two pages, landscape, custom size, scale, ranges, tags and outlines |
| Browsershot | JSON stdin/stdout PHP bridge to actual Browsershot | Real PHP/Browsershot/Puppeteer/Chromium render tested. Serializable PDF options and documented executable settings; arbitrary PHP method callbacks are not supported |
| Cloudflare | Native blocking HTTP API | Local protocol tests verify credentials, options, custom-size CSS, limits and errors. Live account rendering not run |
| Gotenberg | Native multipart HTTP API | Local protocol tests verify files, asymmetric dimensions/margins, basic auth, readiness and errors. Live service rendering not run |
| WeasyPrint | Direct CLI | Real binary tested for multiple pages, custom size, repeating header/footer/counters. No JavaScript. Browser-only scale/ranges/options are errors. Tagged output requires a recent CLI; WeasyPrint creates heading bookmarks itself |
| DOMPDF | JSON stdin/stdout PHP bridge to actual DOMPDF | Real engine tested, including multipage output. Browser-only options are errors; headers/footers are body blocks, not Chromium templates |
| AWS Lambda | PHP bridge to `BrowsershotLambda` | Adapter provided, not live-tested. Requires a host bootstrap with Sidecar dependencies/configuration/container, AWS credentials and a deployed Lambda. No infrastructure provisioning |

Browsershot, DOMPDF and Lambda remain PHP-dependent. They are not Rust rewrites of those engines. Reusing each actual engine preserves its rendering behavior better than silently replacing it with Chromium. Native Chrome, HTTP adapters, WeasyPrint, metadata and encryption do not require PHP.

## Intentional differences

- Builders consume and return owned values. Clone a builder to branch from defaults. Terminal writes return `Result<()>`; byte outputs use `Vec<u8>`. Factory defaults and fakes are runtime-local, not process-global. Drivers and units are explicit. Select a named driver with `pdf.driver(name)?` before calling `view`; use `set_driver(driver)` to replace the driver on an existing builder. The provider's `pdf.driver` defaults to `null` (keep the supplied builder), rather than implicitly selecting Browsershot or requiring Node/PHP.
- Use `name(...).inline()` or `name(...).download()` instead of optional method parameters. Names already ending in `.PDF` are not suffixed again. HTTP filenames reject control characters and use both sanitized ASCII and RFC 5987 UTF-8 names. Mandatory PDF content type/disposition override conflicting custom headers.
- A named disk is descriptive configuration resolved by the application. Pass its adapter to `save_on_disk`; `disk(...).save(...)` errors rather than accidentally writing locally. Queue workers must resolve `job.disk`; there is no hidden global filesystem registry. Storage paths retain the adapter's own validation.
- `Duration` and `SystemTime` replace PHP date intervals and mixed TTL arguments. Zero expires immediately; `cache_forever` is explicit. Cache misses are not distributed locks. Full driver/encrypter/postprocessor identities and serialized browser options enter fingerprints. Explicit keys override fingerprints and must be tenant-safe. Queued generation is not cached.
- Browser customization closures execute immediately into serializable option data. They are not arbitrary PHP `Browsershot` objects and cannot invoke every Puppeteer/Browsershot method. Use driver configuration or an application driver for methods outside the bridge. Native Chrome and Gotenberg reject Puppeteer overrides; Cloudflare accepts PDF option overrides subject to its API.
- Queues serialize rendered HTML and data, never Rust closures or executable source. Use named `Job` follow-ups rather than captured PHP callbacks. Pass the connection's queue adapter explicitly. Driver/encrypter identities must match on the worker. Custom postprocessors require a worker adapter and cannot be implicitly serialized. The worker calls `completed` only after a successful save and `failed` only after terminal failure. Exactly-once delivery, retries, exception payloads for catch callbacks, and durable acknowledgements are application responsibilities, not supplied by the in-memory transport.
- `creation_date` is a raw PDF date string; format application dates before building metadata. Metadata/encryption use a PDF parser rather than regular-expression rewriting. Rewriting changes binary layout and can invalidate existing digital signatures. No signature preservation is claimed. Empty/default metadata currently writes an empty information dictionary.
- Encryption generates a random owner password when none is supplied. This is not password recovery. Debug omits passwords, but serialized jobs contain them. Secure queue/cache storage; don't log payloads. PDF permissions are advisory. `lopdf` supports compressed object streams that the PHP encrypter rejects. Wrong passwords are errors; encryption randomness means output bytes differ across uncached renders.
- All typed numeric options are validated before rendering. Invalid scales, dimensions, margins, ranges and readiness timeouts return errors, not silent renderer defaults. An explicit paper size wins over a named format. Letter is the native browser/HTTP/WeasyPrint default; DOMPDF retains A4. WeasyPrint's CLI timeout is 30 seconds; the HTTP and PHP adapters default to 60 seconds. Unsupported options fail where the adapter checks them rather than being silently dropped as in some PHP drivers.
- Native Chrome uses a new temporary profile for every render, not a configurable persistent profile, to avoid leaking cookies/session data between documents. Startup and operations have separate timeouts; there is no third HTML-loading timeout. Binary defaults to `chromium` on `$PATH`, rather than platform auto-discovery. Browser flags/environment are application-controlled. Sandbox disabling is explicit and defaults off.
- HTTP adapters do not follow redirects or put remote error bodies/credentials in errors. HTTP and process PDF output is limited to 64 MiB by default. Renderer subprocesses receive input via stdin and argument arrays, not shell interpolation. This is not a resource or network sandbox; process descendants and filesystem growth require worker-level limits.
- Image helpers accept bytes plus an allowlisted MIME type. They never fetch arbitrary URLs, read implicit file paths or process PHP Blade directives. Use a view adapter for the application's actual template engine. Escape untrusted data in that adapter.
- Fakes record output operations without rendering, writing or enqueueing. `FakeDriver` alone returns valid blank bytes; attach `PdfFake` to suppress side effects. `contains(&str)` checks one string; use ordinary Rust iteration for an array. Fake assertions inspect typed records instead of PHP facade callbacks.

## Framework additions

Only `spatie-laravel-contracts` is a runtime dependency. The supplied runtime is a dev dependency. Both are bundled under `framework/` so this repository builds without sibling checkouts. No PDF code depends on the runtime's container, database or in-memory implementations.

Additions to the supplied framework workspace:

1. `contracts::output::ViewRenderer` for application-owned named-template rendering.
2. `output::Response = http::Response<Vec<u8>>` and `Responsable` for binary HTTP responses. No router, server or middleware is invented.
3. `output::{Attachment, Attachable}` for mail attachments. No mail transport is invented.
4. `output::Visibility` and `Disk::put_with_visibility`. Existing adapters remain source-compatible; the default supports private writes and rejects unsupported public writes. The memory disk records visibility.
5. `Cache::put_forever`. The default reports unsupported; the memory cache stores optional expiry rather than approximating forever with an enormous TTL.

The existing `Job`, `Queue`, `Runtime`, `ServiceProvider`, configuration and typed-container contracts are reused. No queue contract was added. The input archive's SQLite security fix remains intact (`rusqlite 0.41.1`, bundled `libsqlite3-sys 0.39.1`).

## Documentation and verification

The docs keep all 35 PHP Markdown paths, page titles/weights and narrative headings. `_index.md` labels `main` as `v1`. Rust examples follow the PHP examples' steps and order; application-owned dependencies replace global facades. Controllers hold a configured `PdfFactory` rather than taking extra PDF parameters. Application models, mail messages and view rendering are supplied by the application, not invented package APIs. Queue callbacks use named follow-up jobs, and HTTP tests call the response builder because the supplied contracts do not include a router or HTTP test client.

The guides retain PHP wording wherever the behavior matches. Test-suite and live-engine verification notes belong in this file and the README, not in the usage guides. `scripts/check-docs` checks the pinned upstream inventory, local links, `v1` label, fence language, and doctest inclusion. Every Rust fence executes as a rustdoc example; `no_run` and `ignore` are rejected. Hidden setup supplies application fixtures, fakes and assertions. These examples do not claim to exercise every external renderer; see the renderer table above and the README for live-engine tests.

`scripts/check` runs rustfmt, strict Clippy, normal tests, Markdown doctests, warning-free rustdoc, inventory validation, and unsuppressed cargo audit for the package and bundled framework. `scripts/check-msrv` builds and tests both on Rust 1.89. The root workflow checks Linux, Windows, macOS, MSRV, documentation and both dependency audits. Real renderer tests are opt-in and documented separately. A production queue/mail/cache/storage adapter, live cloud accounts, a deployed Gotenberg service and integration against the eventual framework remain follow-up validation, not verified parity.
