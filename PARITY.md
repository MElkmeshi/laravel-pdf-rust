# Integration and parity

This private, unpublished package uses crates.io `laravel-rust` 0.1.0, not bundled contracts or a substitute runtime. No upstream framework sources are modified or vendored. Rust 1.99+ is required.

## Real framework integration

- `PdfServiceProvider` registers the configured `PdfFactory` for framework injection.
- Body, header, and footer views render with the real MiniJinja engine, including inheritance and HTML escaping. Templates live in `resources/views` and require an application context.
- Async output methods return the real HTTP `Response` and mail `Attachment` types. Routes accept PDF responses directly. Disposition headers use sanitized ASCII and RFC 5987 filenames and reject control characters.
- Named disks resolve through framework storage. `save_on_disk` accepts a framework `Disk`. Path validation and visibility belong to that disk.
- The cache uses the real cache `Repository`, with finite expiration and framework time travel in tests. Keys include rendered HTML, options, encryption, and backend identities. Queued generation bypasses caching.
- `GeneratePdfJob` derives `Queueable` and has a registered framework handler. Dispatch uses the selected default connection and queue name. Workers inject `PdfFactory`, validate driver/encrypter identities, generate bytes, and resolve the named disk. Tests cover the real sync connection, serialized-job runner, and SQLite queue processed by the actual `queue:work` command, including acknowledgement and failed-job checks.
- Synchronous engine calls run on Tokio blocking tasks so HTTP clients and processes do not block the async executor.

## Deliberate breaking changes and framework gaps

There is no Blade engine. Templates use Jinja `.html` syntax, not a fake Blade adapter. There is no translation/localization bridge. Format dates and translated strings in application data.

Output methods are async. The old `ViewRenderer`, `Responsable`, `Attachable`, `Visibility`, `PdfCache`, string-named `Job`, and custom queue adapter contracts are removed. Register the real provider in both web and worker applications. Configure factory defaults explicitly; there is no package `pdf.driver` or `pdf.cache` config namespace.

The framework cache has no forever-write API; `cache_forever` is removed rather than approximated. Set a finite `Duration` or deadline. Public/private visibility is configured per disk, not per PDF write. Framework mail has no built-in SMTP transport; attachment creation is supported, delivery uses its supported transports.

Use framework typed chains or wrapper jobs for callbacks and retries. Captured Rust closures and custom post-processors cannot be serialized. Queue payloads include rendered HTML and may include passwords: secure queue/cache storage and do not log them. Exactly-once delivery is not promised.

## PDF functionality retained

Driver selection, page formats/sizes/margins, orientation, metadata, password encryption and permissions, base64, image helpers, page counters, readiness options, and the optional package `PdfFake` remain available. Unsupported engine options return errors where the adapters validate them. A fake records PDF operations but does not replace framework view rendering.

Chrome uses native DevTools. Cloudflare and Gotenberg use HTTP adapters. WeasyPrint uses its CLI. Browsershot, DOMPDF, and Lambda still use actual PHP engines through the bridge, not a substitute renderer. The existing HTTP protocol tests remain; credentials, deployed cloud services, production mail delivery, Redis/S3, and PHP engine installations are separate deployment checks.

## Verification

`scripts/check` runs formatting, strict Clippy, tests, executable documentation, warning-free rustdoc, guide validation, and the unsuppressed dependency audit. `scripts/check-msrv` checks Rust 1.99. CI covers stable Linux/macOS/Windows and MSRV. Renderer tests require explicit engine dependencies; see README.

Integration tests exercise real template output, HTTP routing and binary bodies, local storage and traversal rejection, cache hits/expiry/corruption, mail attachment bytes, queue dispatch, and serialized jobs. Renderer tests inspect generated PDFs and extracted text. Tests using the package's `FakeDriver` validate framework boundaries, not actual HTML-to-PDF fidelity.
