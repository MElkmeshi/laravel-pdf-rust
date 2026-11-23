---
title: Queued PDF generation
weight: 6
---

PDF generation can be slow, especially with the Browsershot, Cloudflare and Chrome drivers. If you don't need the PDF immediately, you can dispatch the generation to a background queue using `save_queued()`.

## Basic usage

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let invoice = app::Invoice::factory().create();
# let mut queue = spatie_laravel_standin::adapters::MemoryQueue::default();
use serde_json::json;
use spatie_pdf::Format;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .format(Format::A4)
    .save_queued(&mut queue, "default", "invoice.pdf")?;
# fake.assert_queued(|pdf, path| path == "invoice.pdf" && pdf.document.options.format == Some(Format::A4));
# Ok::<(), spatie_pdf::Error>(())
```

This will render the HTML from the view eagerly, then dispatch a queued job that generates the PDF and saves it to the given path. Pass your application's queue adapter and queue name explicitly.

## Callbacks

You can chain `then()` and `catch()` to react to the job's success or failure. Rust uses named, serializable application jobs instead of captured closures. Prepare the job with `queued()`, attach the follow-up jobs, then dispatch it:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, _) = app::setup();
# let invoice = app::Invoice::factory().create();
# let user = "user@example.com";
# let mut queue = spatie_laravel_standin::adapters::MemoryQueue::default();
use serde_json::json;
use spatie_laravel_contracts::Job;

pdf.view("pdfs.invoice", json!({"invoice": invoice}))
    .queued("invoice.pdf")?
    .then(Job {
        name: "invoice.mail".into(),
        payload: json!({"path": "invoice.pdf", "disk": null, "user": user}),
    })
    .catch(Job {
        name: "pdf.log_failure".into(),
        payload: json!({"message": "PDF generation failed"}),
    })
    .dispatch(&mut queue, "default")?;
# use spatie_laravel_contracts::Queue;
# let job: spatie_pdf::GeneratePdfJob = serde_json::from_value(queue.pop("default")?.unwrap().payload)?;
# assert_eq!(job.then_jobs[0].name, "invoice.mail");
# assert_eq!(job.catch_jobs[0].name, "pdf.log_failure");
# Ok::<(), spatie_pdf::Error>(())
```

Include the path the PDF was saved to and the disk name (or `null` for local saves) in the follow-up payload. This makes it easy to retrieve the file afterwards. In your application's handler:

```rust
# let directory = tempfile::tempdir()?;
# let path = directory.path().join("invoice.pdf");
# std::fs::write(&path, spatie_pdf::testing::dummy_pdf()?)?;
# let path = path.to_str().unwrap();
# let disk_name: Option<&str> = None;
# let disk = spatie_laravel_standin::adapters::MemoryDisk::default();
use spatie_laravel_contracts::Disk;

let contents = match disk_name {
    Some(_) => disk.get(path)?,
    None => std::fs::read(path)?,
};
# assert!(contents.starts_with(b"%PDF-"));
# Ok::<(), spatie_pdf::Error>(())
```

The worker calls `completed` after a successful save and `failed` only after retries are exhausted. Your application's failure handler supplies exception details; the package does not serialize exceptions or executable code.

## Queue configuration

You can specify the connection and queue name directly. Pass the connection's `Queue` adapter, here `redis`, as the first argument:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let data = serde_json::json!({"invoice": app::Invoice::factory().create()});
# let mut redis = spatie_laravel_standin::adapters::MemoryQueue::default();
pdf.view("pdfs.invoice", data)
    .save_queued(&mut redis, "pdfs", "invoice.pdf")?;
# fake.assert_queued(|_, path| path == "invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

There is no `PendingDispatch` proxy. Delays, attempts, backoff, timeouts and durable acknowledgements belong to your application's queue worker, rather than chained builder methods.

## Saving to a disk

When using `disk()`, the queued job will save the PDF to the specified disk:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, fake) = app::setup();
# let data = serde_json::json!({"invoice": app::Invoice::factory().create()});
# let mut queue = spatie_laravel_standin::adapters::MemoryQueue::default();
use spatie_laravel_contracts::output::Visibility;

pdf.view("pdfs.invoice", data)
    .disk("s3", Visibility::Private)
    .save_queued(&mut queue, "default", "invoices/invoice.pdf")?;
# fake.assert_queued(|_, path| path == "invoices/invoice.pdf");
# Ok::<(), spatie_pdf::Error>(())
```

Resolve `job.disk` in the worker and pass its adapter to `handle`. The package refuses to write a named-disk job to a local file. Your storage adapter, not this package, supplies public URLs.

## Customizing the job

You can wrap the default job in your application's job type. Rust uses composition instead of extending a base class:

```rust
use spatie_pdf::GeneratePdfJob as BaseJob;

struct GeneratePdfJob {
    job: BaseJob,
    tries: u32,
    timeout: std::time::Duration,
    backoff: std::time::Duration,
}
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (pdf, _) = app::setup();
# let job = GeneratePdfJob { job: pdf.html("Invoice").queued("invoice.pdf")?, tries: 3, timeout: std::time::Duration::from_secs(120), backoff: std::time::Duration::from_secs(30) };
# assert_eq!(job.job.path, "invoice.pdf");
# assert_eq!(job.tries, 3);
# assert_eq!(job.timeout.as_secs(), 120);
# assert_eq!(job.backoff.as_secs(), 30);
# Ok::<(), spatie_pdf::Error>(())
```

This lets your worker set defaults like retry attempts, timeouts, or a default queue for all queued PDF jobs. There is no `job` class-name config key; register the wrapper with your worker.

## Limitations

Rust closures are not serialized. Browser option closures run immediately and leave serializable option data, so these can be queued. Driver and encrypter identities must match the producer. Custom post-processors require an application worker adapter and cannot be queued implicitly. Queued generation does not use the synchronous cache. Queue payloads containing passwords are sensitive.

## Testing

When using `PdfFake`, you can assert that PDFs were queued:

```rust
# mod app { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/docs.rs")); }
# let (mut pdf, _) = app::setup();
# let mut queue = spatie_laravel_standin::adapters::MemoryQueue::default();
use spatie_pdf::testing::PdfFake;

let fake = PdfFake::default();
pdf.defaults(pdf.builder().fake(&fake));

// ... your code that queues a PDF ...
# pdf.html("Total").save_queued(&mut queue, "default", "invoice.pdf")?;

fake.assert_queued(|_, path| path == "invoice.pdf");

// Or use a callable for more detailed assertions:
fake.assert_queued(|pdf, path| {
    path == "invoice.pdf" && pdf.request.html.contains("Total")
});

// Assert nothing was queued in a separate test:
# let fake = PdfFake::default();
fake.assert_not_queued();

// Assert a specific path was not queued:
assert!(!fake.records().iter().any(|pdf| {
    pdf.operation == spatie_pdf::testing::Operation::Queued("other.pdf".into())
}));
# Ok::<(), spatie_pdf::Error>(())
```
