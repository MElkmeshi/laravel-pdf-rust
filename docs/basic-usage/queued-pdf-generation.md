---
title: Queued PDF generation
weight: 6
---

`GeneratePdfJob` is a real framework `Queueable` job registered as `spatie.pdf.generate`. Register `PdfServiceProvider` in the producer and worker applications so the handler can resolve the factory and its driver configuration.

## Basic usage

Render views before dispatch, then let the framework execute the job and resolve its named storage disk:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
# let (pdf, fake) = app::setup();
pdf.html("<h1>Invoice 391</h1>").disk("local")
    .save_queued("pdfs", "invoices/391.pdf").await?;
# fake.assert_queued(|_, path| path == "invoices/391.pdf");
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

The configured default queue connection is used. A `sync` connection executes immediately; a database or Redis connection waits for a worker.

## Queue configuration

For a particular connection, dispatch the typed job through the real framework API:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use laravel::queue;
use spatie_pdf::{PdfBuilder, testing::FakeDriver};
# let fake = queue::fake();
let job = PdfBuilder::new(FakeDriver).html("Invoice").disk("local").queued("invoice.pdf")?;
queue::dispatch(job).on_connection("database").on_queue("pdfs").await?;
# fake.assert_pushed::<spatie_pdf::GeneratePdfJob>();
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

Use framework chains and typed callback jobs for follow-ups. The old string-named `Job` payloads and manual `completed`/`failed` methods are removed. Framework workers own retries, acknowledgement, and terminal failure handling. An application wrapper job can set its own retry policy and call `GeneratePdfJob::generate` with the configured driver and encrypter.

## Limitations

The worker must register a driver and encrypter whose identities match the producer. Custom post-processors cannot be serialized and are rejected by `queued`. Queue input contains rendered HTML and may contain encryption passwords; secure queue storage accordingly. Queued generation does not use the builder's cache. The framework's job test runner tests payload encoding, restoration, and execution; the package also tests dispatch through the real sync connection and saving through a real disk.
