---
title: Queued PDF generation
weight: 6
---

`GeneratePdfJob` is a framework `Queueable` job registered as `spatie.pdf.generate`. Register `service_provider(factory)` in the producer and worker applications so the handler can resolve the factory and its driver configuration.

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

Use framework chains and typed callback jobs for follow-ups. Framework workers own retries, acknowledgement, and terminal failure handling.

## Replacing the generation job

Wrap `GeneratePdfJob` in your own native job and select it on the factory's default builder. This applies to every builder produced by that factory, including named drivers. Your handler can call `run(&factory)` to retain driver and encrypter resolution, and can define a native `failed` hook.

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# app::run(async || {
use laravel::{container::Inject, queue::{self, Queueable, job}, time::ToSpan};
use spatie_pdf::{GeneratePdfJob, PdfBuilder, PdfFactory};
# use spatie_pdf::testing::FakeDriver;

#[derive(Queueable)]
struct InvoicePdf { pdf: GeneratePdfJob }

impl From<GeneratePdfJob> for InvoicePdf {
    fn from(pdf: GeneratePdfJob) -> Self { Self { pdf } }
}

#[job(name = "app.invoice-pdf", queue = "invoices", tries = 5, timeout = 2.minutes())]
impl InvoicePdf {
    async fn handle(self, factory: Inject<PdfFactory>) -> laravel::Result<()> {
        self.pdf.run(&factory).await?;
        Ok(())
    }
}

# let driver = FakeDriver;
let factory = PdfFactory::new(PdfBuilder::new(driver).job::<InvoicePdf>());
# let fake = queue::fake();
factory.html("Invoice 391").disk("local")
    .on_connection("database")
    .enqueue("invoices/391.pdf").await?;
# fake.assert_pushed_where::<InvoicePdf>(|job| job.queue() == "invoices" && job.connection() == "database");
# fake.assert_not_pushed::<GeneratePdfJob>();
# Ok(())
# })?;
# Ok::<(), spatie_pdf::Error>(())
```

`enqueue` preserves the custom job's default queue. `.on_queue("urgent")` or `save_queued("urgent", path)` overrides it. To use native chains, delays, groups, or deduplication, wrap the payload returned by `.queued(path)?` yourself and pass your job to `queue::dispatch` or `queue::chain`.

## Limitations

The worker must register a driver and encrypter whose identities match the producer. Custom post-processors cannot be serialized and are rejected by `queued`. Queue input contains rendered HTML and may contain encryption passwords; secure queue storage accordingly. Queued generation does not use the builder's cache. The framework's job test runner tests payload encoding, restoration, and execution; the package also tests dispatch through the real sync connection and saving through a real disk.
