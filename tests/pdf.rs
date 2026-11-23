use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use spatie_laravel_contracts::{
    Cache, Clock, Config, Disk, Job, Queue, Runtime,
    output::{Attachable, Responsable, ViewRenderer, Visibility},
    resolve,
};
use spatie_laravel_standin::{
    Application,
    adapters::{MemoryCache, MemoryDisk, MemoryQueue},
};
use spatie_pdf::{
    drivers::PdfDriver,
    testing::{FakeDriver, PdfFake, dummy_pdf},
    *,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

#[allow(dead_code)]
#[path = "fixtures/docs.rs"]
mod docs;

#[derive(Clone)]
struct CountingDriver {
    calls: Arc<AtomicUsize>,
    identity: &'static str,
}
impl PdfDriver for CountingDriver {
    fn generate_pdf(&self, _: &RenderRequest) -> Result<Vec<u8>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        dummy_pdf()
    }
    fn cache_identity(&self) -> String {
        self.identity.into()
    }
}
struct InvoiceViews;
impl ViewRenderer for InvoiceViews {
    fn render(&self, name: &str, data: &Value) -> spatie_laravel_contracts::Result<String> {
        Ok(format!("{name}: {}", data["total"].as_u64().unwrap_or(0)))
    }
}
#[derive(Default)]
struct TestClock(AtomicU64);
impl Clock for TestClock {
    fn now(&self) -> Duration {
        Duration::from_secs(self.0.load(Ordering::SeqCst))
    }
}
fn cached(clock: Arc<TestClock>) -> (PdfBuilder, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let builder = PdfBuilder::new(CountingDriver {
        calls: calls.clone(),
        identity: "one",
    })
    .html("invoice")
    .cache_store(DefaultPdfCache {
        store: Arc::new(MemoryCache::new(clock)),
        prefix: "pdf".into(),
    })
    .cache();
    (builder, calls)
}

#[test]
fn views_defaults_and_conditional_formatting_are_isolated() -> Result<()> {
    let factory = PdfFactory::new(
        PdfBuilder::new(FakeDriver)
            .views(InvoiceViews)
            .format(Format::A3)
            .header_view("header", json!({"total": 7})),
    );
    let first = factory
        .view("invoice", json!({"total": 391}))
        .when(true, PdfBuilder::landscape)
        .unless(false, |pdf| pdf.footer_html("footer"));
    let request = first.request()?;
    assert_eq!(request.html, "invoice: 391");
    assert_eq!(request.header_html.as_deref(), Some("header: 7"));
    assert_eq!(request.footer_html.as_deref(), Some("footer"));
    assert_eq!(request.options.orientation, Orientation::Landscape);
    assert_eq!(
        factory.builder().document.options.orientation,
        Orientation::Portrait
    );
    assert_eq!(factory.builder().document.options.format, Some(Format::A3));
    assert_eq!(first.html("replacement").request()?.html, "replacement");
    Ok(())
}

#[test]
fn response_and_mail_contracts_preserve_binary_bytes_and_safe_names() -> Result<()> {
    let mut headers = http::HeaderMap::new();
    headers.insert("x-invoice", "391".parse().unwrap());
    let builder = PdfBuilder::new(FakeDriver)
        .name("résumé\".PDF")
        .download()
        .headers(headers);
    let response = Responsable::to_response(&builder)?;
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "application/pdf");
    assert_eq!(response.headers()["x-invoice"], "391");
    assert_eq!(
        response.headers()["content-disposition"],
        "attachment; filename=\"r_sum__.PDF\"; filename*=UTF-8''r%C3%A9sum%C3%A9%22.PDF"
    );
    let attachment = Attachable::to_mail_attachment(&builder)?;
    assert_eq!(attachment.name, "résumé\".PDF");
    assert_eq!(attachment.mime, "application/pdf");
    assert_eq!(
        lopdf::Document::load_mem(&attachment.bytes)?
            .get_pages()
            .len(),
        1
    );
    assert_eq!(
        lopdf::Document::load_mem(&STANDARD.decode(builder.base64()?).unwrap())?
            .get_pages()
            .len(),
        1
    );
    assert!(
        PdfBuilder::new(FakeDriver)
            .name("bad\r\nX-Injected: true")
            .to_response()
            .is_err()
    );
    Ok(())
}

#[test]
fn invalid_options_are_rejected_before_rendering() {
    let calls = Arc::new(AtomicUsize::new(0));
    let builder = PdfBuilder::new(CountingDriver {
        calls: calls.clone(),
        identity: "one",
    });
    for scale in [f64::NAN, f64::INFINITY, 0.099, 2.001] {
        assert!(builder.clone().scale(scale).generate_pdf_content().is_err());
    }
    for ranges in ["", "0", "3-1", "1-2-3", "-1", "1,"] {
        assert!(
            builder
                .clone()
                .page_ranges(ranges)
                .generate_pdf_content()
                .is_err()
        );
    }
    assert!(
        builder
            .clone()
            .paper_size(-3.0, 5.0, Unit::Inch)
            .generate_pdf_content()
            .is_err()
    );
    assert!(
        builder
            .margins(1.0, -2.0, 3.0, 4.0, Unit::Millimeter)
            .generate_pdf_content()
            .is_err()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn cache_covers_render_inputs_not_response_names_and_expires_at_boundary() -> Result<()> {
    let clock = Arc::new(TestClock::default());
    let (builder, calls) = cached(clock.clone());
    let builder = builder.cache_for(Duration::from_secs(10));
    builder.to_response()?;
    builder
        .clone()
        .name("another")
        .download()
        .to_mail_attachment()?;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    builder
        .clone()
        .header_html("changed")
        .generate_pdf_content()?;
    builder.clone().landscape().generate_pdf_content()?;
    builder
        .clone()
        .set_driver(CountingDriver {
            calls: calls.clone(),
            identity: "two",
        })
        .generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    clock.0.store(9, Ordering::SeqCst);
    builder.generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    clock.0.store(10, Ordering::SeqCst);
    builder.generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 5);
    builder.clone().dont_cache().generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 6);
    Ok(())
}

#[test]
fn cache_supports_zero_forever_explicit_keys_and_reports_corruption() -> Result<()> {
    let clock = Arc::new(TestClock::default());
    let (builder, calls) = cached(clock.clone());
    let forever = builder.clone().cache_forever().cache_key("forever");
    forever.generate_pdf_content()?;
    clock.0.store(u64::MAX / 2, Ordering::SeqCst);
    forever.generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let zero = builder.clone().cache_for(Duration::ZERO).cache_key("zero");
    zero.generate_pdf_content()?;
    zero.generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    builder
        .cache_key("forever")
        .html("explicit replacement intentionally reuses bytes")
        .generate_pdf_content()?;
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    let store = Arc::new(MemoryCache::default());
    store.put("pdf:bad", json!(42), Duration::from_secs(5))?;
    assert!(
        PdfBuilder::new(FakeDriver)
            .cache_store(DefaultPdfCache {
                store,
                prefix: "pdf".into()
            })
            .cache_key("bad")
            .generate_pdf_content()
            .is_err()
    );
    Ok(())
}

#[test]
fn encryption_roundtrips_both_passwords_and_preserves_metadata_and_permissions() -> Result<()> {
    let pdf = PdfBuilder::new(FakeDriver)
        .meta(PdfMetadata {
            title: Some("Factuur café (391)".into()),
            author: Some("Spatie".into()),
            creation_date: Some("D:20261123120000+01'00'".into()),
            ..Default::default()
        })
        .encrypt(PdfEncryption {
            user_password: "reader-391".into(),
            owner_password: Some("owner-927".into()),
            permissions: Some(vec![Permission::Print, Permission::Copy]),
        })
        .generate_pdf_content()?;
    assert!(decrypt(&pdf, "wrong").is_err());
    for password in ["reader-391", "owner-927"] {
        let bytes = decrypt(&pdf, password)?;
        let document = lopdf::Document::load_mem(&bytes)?;
        assert!(!document.is_encrypted());
        assert_eq!(document.get_pages().len(), 1);
        let info = document.get_dictionary(document.trailer.get(b"Info")?.as_reference()?)?;
        let title = info.get(b"Title")?.as_str()?;
        assert_eq!(
            title,
            [
                vec![0xfe, 0xff],
                "Factuur café (391)"
                    .encode_utf16()
                    .flat_map(u16::to_be_bytes)
                    .collect()
            ]
            .concat()
        );
    }
    let document = lopdf::Document::load_mem(&pdf)?;
    let encryption = document.get_dictionary(document.trailer.get(b"Encrypt")?.as_reference()?)?;
    assert_eq!(encryption.get(b"R")?.as_i64()?, 6);
    let permissions = encryption.get(b"P")?.as_i64()?;
    assert_ne!(permissions & 4, 0);
    assert_ne!(permissions & 16, 0);
    assert_eq!(permissions & 8, 0);
    let config = PdfEncryption {
        user_password: "secret-value".into(),
        owner_password: None,
        permissions: None,
    };
    assert!(!format!("{config:?}").contains("secret-value"));
    Ok(())
}

#[test]
fn metadata_encryption_and_visibility_apply_to_disk_and_queued_outputs() -> Result<()> {
    let mut disk = MemoryDisk::default();
    let builder = PdfBuilder::new(FakeDriver)
        .html("Total 391")
        .disk("s3", Visibility::Public)
        .meta(PdfMetadata {
            title: Some("Invoice".into()),
            ..Default::default()
        })
        .encrypt(PdfEncryption {
            user_password: "reader".into(),
            owner_password: None,
            permissions: None,
        });
    builder.save_on_disk(&mut disk, "invoice.pdf")?;
    assert_eq!(disk.visibility("invoice.pdf"), Some(Visibility::Public));
    assert!(decrypt(&disk.get("invoice.pdf")?, "reader").is_ok());
    assert!(builder.save("must-not-write.pdf").is_err());
    let mut queue = MemoryQueue::default();
    let job = builder
        .queued("queued.pdf")?
        .then(Job {
            name: "notify".into(),
            payload: json!({"id":391}),
        })
        .catch(Job {
            name: "alert".into(),
            payload: Value::Null,
        });
    job.dispatch(&mut queue, "pdf")?;
    assert!(queue.pop("other")?.is_none());
    let job: GeneratePdfJob = serde_json::from_value(queue.pop("pdf")?.unwrap().payload)?;
    assert_eq!(job.request.html, "Total 391");
    job.handle(
        Arc::new(FakeDriver),
        Some(&mut disk),
        Arc::new(DefaultPdfEncrypter),
    )?;
    assert!(decrypt(&disk.get("queued.pdf")?, "reader").is_ok());
    assert_eq!(disk.visibility("queued.pdf"), Some(Visibility::Public));
    job.completed(&mut queue, "events")?;
    assert_eq!(queue.pop("events")?.unwrap().name, "notify");
    job.failed(&mut queue, "failures")?;
    assert_eq!(queue.pop("failures")?.unwrap().name, "alert");
    assert!(
        job.handle(Arc::new(FakeDriver), None, Arc::new(DefaultPdfEncrypter))
            .is_err()
    );
    Ok(())
}

#[test]
fn queued_file_writes_are_real_and_driver_mismatch_is_rejected() -> Result<()> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("invoice.pdf");
    let mut queue = MemoryQueue::default();
    let job = PdfBuilder::new(FakeDriver).save_queued(&mut queue, "pdf", path.to_string_lossy())?;
    assert!(!path.exists());
    job.handle(Arc::new(FakeDriver), None, Arc::new(DefaultPdfEncrypter))?;
    assert_eq!(lopdf::Document::load(&path)?.get_pages().len(), 1);
    assert!(
        job.handle(
            Arc::new(CountingDriver {
                calls: Arc::default(),
                identity: "wrong"
            }),
            None,
            Arc::new(DefaultPdfEncrypter)
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn fakes_never_render_write_or_enqueue_but_produce_valid_pdf_bytes() -> Result<()> {
    struct ExplodingDriver;
    impl PdfDriver for ExplodingDriver {
        fn generate_pdf(&self, _: &RenderRequest) -> Result<Vec<u8>> {
            panic!("fake reached real driver")
        }
        fn cache_identity(&self) -> String {
            "exploding".into()
        }
    }
    let fake = PdfFake::default();
    let builder = PdfBuilder::new(ExplodingDriver)
        .views(InvoiceViews)
        .fake(&fake)
        .view("invoice", json!({"total":391}))
        .header_html("Header")
        .name("invoice")
        .download()
        .browser_options(|options| {
            options.insert("printBackground".into(), json!(false));
        });
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("not-written.pdf");
    builder.save(&path)?;
    assert!(!path.exists());
    let response = builder.to_response()?;
    assert_eq!(
        lopdf::Document::load_mem(response.body())?
            .get_pages()
            .len(),
        1
    );
    let mut queue = MemoryQueue::default();
    builder.save_queued(&mut queue, "pdf", "queued.pdf")?;
    assert!(queue.pop("pdf")?.is_none());
    fake.assert_saved(|pdf, _| pdf.document.name == "invoice.pdf");
    fake.assert_responded_with_pdf(|pdf| pdf.download);
    fake.assert_view_is("invoice");
    fake.assert_view_has("total", &json!(391));
    fake.assert_see(&["391", "Header"]);
    fake.assert_dont_see("other total");
    fake.assert_queued(|_, path| path == "queued.pdf");
    fake.assert_browser_options(|options| options.get("printBackground") == Some(&json!(false)));
    assert_eq!(fake.records().len(), 3);
    assert!(std::panic::catch_unwind(|| fake.assert_see(&["absent"])).is_err());
    Ok(())
}

#[test]
fn provider_uses_explicit_runtime_local_factory_and_configuration() -> Result<()> {
    let mut config = spatie_laravel_standin::JsonConfig::default();
    config.set("pdf.driver", json!("custom"))?;
    let mut factory = PdfFactory::new(PdfBuilder::new(FakeDriver));
    factory.register_driver(
        "custom",
        CountingDriver {
            calls: Arc::default(),
            identity: "custom",
        },
    );
    let application = Application::boot(config, &[&PdfServiceProvider { factory }])?;
    let factory = resolve::<PdfFactory>(application.container())?;
    assert!(
        factory
            .html("one")
            .generate_pdf_content()?
            .starts_with(b"%PDF-")
    );
    assert!(factory.driver("missing").is_err());
    assert_eq!(
        application.config().get("pdf.driver"),
        Some(json!("custom"))
    );
    let app = Application::boot(
        spatie_laravel_standin::JsonConfig::default(),
        &[&PdfServiceProvider {
            factory: PdfFactory::new(PdfBuilder::new(FakeDriver)),
        }],
    )?;
    assert!(
        resolve::<PdfFactory>(app.container())?
            .builder()
            .generate_pdf_content()?
            .starts_with(b"%PDF-")
    );
    for name in [json!("chrome"), json!(123)] {
        let mut config = spatie_laravel_standin::JsonConfig::default();
        config.set("pdf.driver", name)?;
        assert!(
            Application::boot(
                config,
                &[&PdfServiceProvider {
                    factory: PdfFactory::new(PdfBuilder::new(FakeDriver)),
                }]
            )
            .is_err()
        );
    }
    Ok(())
}

#[test]
fn helpers_emit_explicit_html_without_implicit_io() -> Result<()> {
    assert_eq!(
        inlined_image(b"abc", "image/png")?,
        "<img src=\"data:image/png;base64,YWJj\">"
    );
    assert!(inlined_image(b"abc", "image/png\" onerror=\"bad").is_err());
    assert!(PAGE_BREAK.contains("page-break-after"));
    assert!(PAGE_NUMBER.contains("pageNumber"));
    assert!(TOTAL_PAGES.contains("totalPages"));
    Ok(())
}
