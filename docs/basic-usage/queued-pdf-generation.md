---
title: Queued PDF generation
weight: 6
---

PDF generation can be slow, especially with the Browsershot, Cloudflare and Chrome drivers. If you don't need the PDF immediately, you can dispatch the generation to a background queue using `save_queued()`.

## Basic usage

```rust
use spatie_pdf::{PdfBuilder, GeneratePdfJob, DefaultPdfEncrypter, testing::FakeDriver};
use spatie_laravel_contracts::Queue;
use spatie_laravel_standin::adapters::MemoryQueue;
use std::sync::Arc;

let directory = tempfile::tempdir()?;
let path = directory.path().join("invoice.pdf");
let mut queue = MemoryQueue::default();
PdfBuilder::new(FakeDriver).html("Invoice #123")
    .save_queued(&mut queue, "pdfs", path.to_string_lossy())?;

let payload = queue.pop("pdfs")?.unwrap();
let job: GeneratePdfJob = serde_json::from_value(payload.payload)?;
job.handle(Arc::new(FakeDriver), None, Arc::new(DefaultPdfEncrypter))?;
assert!(path.exists());
# Ok::<(), spatie_pdf::Error>(())
```

Views are rendered before dispatch. The job stores the rendered HTML, header, footer, options, metadata, encryption, destination and driver identity.

## Callbacks

Use `builder.queued(path)?.then(job).catch(job)` to prepare a job with named serializable follow-up jobs, then call `dispatch(queue, queue_name)`. The worker calls `completed` after a successful save and `failed` only after retries are exhausted. Unlike captured PHP closures, follow-ups contain data rather than executable code.

## Queue configuration

Pass the connection's `Queue` adapter and a queue name explicitly. The worker owns attempts, backoff, timeout, acknowledgements and failure delivery. The in-memory queue is a test adapter, not a durable worker.

## Saving to a disk

Call `disk(name, visibility)` before preparing the job. Resolve `job.disk` in the worker and pass its adapter to `handle`. The package refuses to silently write a named-disk job to a local file.

## Customizing the job

Wrap `GeneratePdfJob` in your application's job type to set retry policy. Driver and encrypter identities must match the producer. Custom post-processors require an application worker adapter and cannot be queued implicitly.

## Limitations

Rust closures are not serialized. Browser option closures run immediately and leave serializable option data, so these can be queued. Queued generation does not use the synchronous cache. Queue payloads containing passwords are sensitive.

## Testing

Use `PdfFake::assert_queued` or `assert_not_queued`. While faking, nothing is pushed to the real queue.
