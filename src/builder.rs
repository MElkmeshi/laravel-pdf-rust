use crate::{drivers::PdfDriver, *};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use spatie_laravel_contracts::{
    Cache, Disk, Job, Queue, Runtime, ServiceProvider, instance,
    output::{Attachable, Attachment, Responsable, Response, ViewRenderer, Visibility},
};
use std::{collections::BTreeMap, path::Path, sync::Arc, time::Duration};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub name: String,
    pub data: Value,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PdfDocument {
    pub html: String,
    pub header_html: Option<String>,
    pub footer_html: Option<String>,
    pub view: Option<View>,
    pub header_view: Option<View>,
    pub footer_view: Option<View>,
    pub options: PdfOptions,
    pub metadata: Option<PdfMetadata>,
    pub encryption: Option<PdfEncryption>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderRequest {
    pub html: String,
    pub header_html: Option<String>,
    pub footer_html: Option<String>,
    pub options: PdfOptions,
}

pub trait PdfCache: Send + Sync {
    fn remember(
        &self,
        fingerprint: &str,
        key: Option<&str>,
        ttl: Option<Duration>,
        generate: &mut dyn FnMut() -> Result<Vec<u8>>,
    ) -> Result<Vec<u8>>;
}

pub struct DefaultPdfCache {
    pub store: Arc<dyn Cache>,
    pub prefix: String,
}
impl PdfCache for DefaultPdfCache {
    fn remember(
        &self,
        fingerprint: &str,
        key: Option<&str>,
        ttl: Option<Duration>,
        generate: &mut dyn FnMut() -> Result<Vec<u8>>,
    ) -> Result<Vec<u8>> {
        let key = format!("{}:{}", self.prefix, key.unwrap_or(fingerprint));
        if let Some(value) = self.store.get(&key)? {
            let encoded = value
                .as_str()
                .ok_or_else(|| Error::Invalid("invalid cached PDF".into()))?;
            return STANDARD
                .decode(encoded)
                .map_err(|_| Error::Invalid("invalid cached PDF encoding".into()));
        }
        let bytes = generate()?;
        match ttl {
            Some(ttl) => self.store.put(&key, json!(STANDARD.encode(&bytes)), ttl)?,
            None => self
                .store
                .put_forever(&key, json!(STANDARD.encode(&bytes)))?,
        }
        Ok(bytes)
    }
}

#[derive(Clone)]
pub struct PdfBuilder {
    pub document: PdfDocument,
    driver: Arc<dyn PdfDriver>,
    views: Option<Arc<dyn ViewRenderer>>,
    encrypter: Arc<dyn PdfEncrypter>,
    processors: Vec<Arc<dyn PdfPostProcessor>>,
    cache: Option<Arc<dyn PdfCache>>,
    cache_enabled: bool,
    cache_ttl: Option<Duration>,
    cache_key: Option<String>,
    headers: http::HeaderMap,
    disposition: &'static str,
    disk_name: Option<String>,
    visibility: Visibility,
    recorder: Option<testing::PdfFake>,
}

impl std::fmt::Debug for PdfBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PdfBuilder")
            .field("document", &self.document)
            .finish_non_exhaustive()
    }
}

impl PdfBuilder {
    pub fn new(driver: impl PdfDriver + 'static) -> Self {
        Self::with_driver(Arc::new(driver))
    }
    pub fn with_driver(driver: Arc<dyn PdfDriver>) -> Self {
        Self {
            document: PdfDocument::default(),
            driver,
            views: None,
            encrypter: Arc::new(DefaultPdfEncrypter),
            processors: vec![],
            cache: None,
            cache_enabled: false,
            cache_ttl: Some(Duration::from_secs(86400)),
            cache_key: None,
            headers: http::HeaderMap::new(),
            disposition: "inline",
            disk_name: None,
            visibility: Visibility::Private,
            recorder: None,
        }
    }
    pub fn set_driver(mut self, driver: impl PdfDriver + 'static) -> Self {
        self.driver = Arc::new(driver);
        self
    }
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.document.html = html.into();
        self.document.view = None;
        self
    }
    pub fn header_html(mut self, html: impl Into<String>) -> Self {
        self.document.header_html = Some(html.into());
        self.document.header_view = None;
        self
    }
    pub fn footer_html(mut self, html: impl Into<String>) -> Self {
        self.document.footer_html = Some(html.into());
        self.document.footer_view = None;
        self
    }
    pub fn views(mut self, renderer: impl ViewRenderer + 'static) -> Self {
        self.views = Some(Arc::new(renderer));
        self
    }
    pub fn view(mut self, name: impl Into<String>, data: Value) -> Self {
        self.document.view = Some(View {
            name: name.into(),
            data,
        });
        self
    }
    pub fn header_view(mut self, name: impl Into<String>, data: Value) -> Self {
        self.document.header_view = Some(View {
            name: name.into(),
            data,
        });
        self
    }
    pub fn footer_view(mut self, name: impl Into<String>, data: Value) -> Self {
        self.document.footer_view = Some(View {
            name: name.into(),
            data,
        });
        self
    }
    pub fn name(mut self, name: impl Into<String>) -> Self {
        let mut name = name.into();
        if !name.to_ascii_lowercase().ends_with(".pdf") {
            name.push_str(".pdf");
        }
        self.document.name = name;
        self
    }
    pub fn inline(mut self) -> Self {
        self.disposition = "inline";
        self
    }
    pub fn download(mut self) -> Self {
        self.disposition = "attachment";
        if self.document.name.is_empty() {
            self = self.name("download");
        }
        self
    }
    pub fn is_inline(&self) -> bool {
        self.disposition == "inline"
    }
    pub fn is_download(&self) -> bool {
        self.disposition == "attachment"
    }
    pub fn headers(mut self, headers: http::HeaderMap) -> Self {
        self.headers.extend(headers);
        self
    }
    pub fn format(mut self, format: Format) -> Self {
        self.document.options.format = Some(format);
        self
    }
    pub fn paper_size(mut self, width: f64, height: f64, unit: Unit) -> Self {
        self.document.options.paper_size = Some(PaperSize {
            width,
            height,
            unit,
        });
        self
    }
    pub fn margins(mut self, top: f64, right: f64, bottom: f64, left: f64, unit: Unit) -> Self {
        self.document.options.margins = Some(Margins {
            top,
            right,
            bottom,
            left,
            unit,
        });
        self
    }
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.document.options.orientation = orientation;
        self
    }
    pub fn landscape(self) -> Self {
        self.orientation(Orientation::Landscape)
    }
    pub fn portrait(self) -> Self {
        self.orientation(Orientation::Portrait)
    }
    pub fn scale(mut self, scale: f64) -> Self {
        self.document.options.scale = Some(scale);
        self
    }
    pub fn page_ranges(mut self, ranges: impl Into<String>) -> Self {
        self.document.options.page_ranges = Some(ranges.into());
        self
    }
    pub fn tagged(mut self) -> Self {
        self.document.options.tagged = true;
        self
    }
    pub fn document_outline(mut self) -> Self {
        self.document.options.document_outline = true;
        self
    }
    pub fn wait_until_ready(self) -> Self {
        self.wait_for("window.pdfReady === true", Duration::from_secs(30))
    }
    pub fn wait_for(mut self, expression: impl Into<String>, timeout: Duration) -> Self {
        self.document.options.readiness = Some(Readiness {
            expression: expression.into(),
            timeout_ms: timeout.as_millis().try_into().unwrap_or(u64::MAX),
        });
        self
    }
    pub fn meta(mut self, metadata: PdfMetadata) -> Self {
        self.document.metadata = Some(metadata);
        self
    }
    pub fn encrypt(mut self, encryption: PdfEncryption) -> Self {
        self.document.encryption = Some(encryption);
        self
    }
    pub fn encrypter(mut self, encrypter: impl PdfEncrypter + 'static) -> Self {
        self.encrypter = Arc::new(encrypter);
        self
    }
    pub fn post_process(mut self, processor: impl PdfPostProcessor + 'static) -> Self {
        self.processors.push(Arc::new(processor));
        self
    }
    pub fn browser_options(mut self, customize: impl FnOnce(&mut BTreeMap<String, Value>)) -> Self {
        customize(&mut self.document.options.browser_options);
        self
    }
    pub fn when(self, condition: bool, apply: impl FnOnce(Self) -> Self) -> Self {
        if condition { apply(self) } else { self }
    }
    pub fn unless(self, condition: bool, apply: impl FnOnce(Self) -> Self) -> Self {
        self.when(!condition, apply)
    }
    pub fn cache_store(mut self, cache: impl PdfCache + 'static) -> Self {
        self.cache = Some(Arc::new(cache));
        self
    }
    pub fn cache(mut self) -> Self {
        self.cache_enabled = true;
        self
    }
    pub fn cache_for(mut self, ttl: Duration) -> Self {
        self.cache_enabled = true;
        self.cache_ttl = Some(ttl);
        self
    }
    pub fn cache_forever(mut self) -> Self {
        self.cache_enabled = true;
        self.cache_ttl = None;
        self
    }
    pub fn cache_until(self, deadline: std::time::SystemTime) -> Self {
        self.cache_for(
            deadline
                .duration_since(std::time::SystemTime::now())
                .unwrap_or_default(),
        )
    }
    pub fn cache_key(mut self, key: impl Into<String>) -> Self {
        self.cache_enabled = true;
        self.cache_key = Some(key.into());
        self
    }
    pub fn dont_cache(mut self) -> Self {
        self.cache_enabled = false;
        self
    }
    pub fn disk(mut self, name: impl Into<String>, visibility: Visibility) -> Self {
        self.disk_name = Some(name.into());
        self.visibility = visibility;
        self
    }
    pub fn fake(mut self, fake: &testing::PdfFake) -> Self {
        self.recorder = Some(fake.clone());
        self
    }
    fn render_view(&self, view: &Option<View>, html: &Option<String>) -> Result<Option<String>> {
        match view {
            Some(view) => Ok(Some(
                self.views
                    .as_ref()
                    .ok_or(Error::Unsupported("views without a ViewRenderer"))?
                    .render(&view.name, &view.data)?,
            )),
            None => Ok(html.clone()),
        }
    }
    pub fn request(&self) -> Result<RenderRequest> {
        self.document.options.validate()?;
        Ok(RenderRequest {
            html: self
                .render_view(&self.document.view, &Some(self.document.html.clone()))?
                .filter(|html| !html.is_empty())
                .unwrap_or_else(|| "&nbsp".into()),
            header_html: self
                .render_view(&self.document.header_view, &self.document.header_html)?,
            footer_html: self
                .render_view(&self.document.footer_view, &self.document.footer_html)?,
            options: self.document.options.clone(),
        })
    }
    pub fn contains(&self, text: &str) -> Result<bool> {
        let request = self.request()?;
        Ok(
            [Some(request.html), request.header_html, request.footer_html]
                .into_iter()
                .flatten()
                .any(|html| html.contains(text)),
        )
    }
    fn generate(&self, request: &RenderRequest) -> Result<Vec<u8>> {
        if request.options.readiness.is_some() && !self.driver.supports_readiness() {
            return Err(Error::Unsupported("readiness"));
        }
        let mut bytes = self.driver.generate_pdf(request)?;
        if !bytes.starts_with(b"%PDF-") {
            return Err(Error::Backend(
                "renderer returned a non-PDF response".into(),
            ));
        }
        if let Some(metadata) = &self.document.metadata {
            bytes = processing::metadata(&bytes, metadata)?;
        }
        for processor in &self.processors {
            bytes = processor.process(bytes)?;
        }
        if let Some(encryption) = &self.document.encryption {
            bytes = self.encrypter.encrypt(&bytes, encryption)?;
        }
        Ok(bytes)
    }
    pub fn generate_pdf_content(&self) -> Result<Vec<u8>> {
        let request = self.request()?;
        if let Some(fake) = &self.recorder {
            fake.record(testing::Operation::Generated, self, &request)?;
            return testing::dummy_pdf();
        }
        if !self.cache_enabled {
            return self.generate(&request);
        }
        let cache = self
            .cache
            .as_ref()
            .ok_or(Error::Unsupported("caching without a cache store"))?;
        let fingerprint = serde_json::to_vec(&(
            &request,
            &self.document.metadata,
            &self.document.encryption,
            self.driver.cache_identity(),
            self.encrypter.cache_identity(),
            self.processors
                .iter()
                .map(|processor| processor.cache_identity())
                .collect::<Vec<_>>(),
        ))?;
        let fingerprint = format!("{:x}", Sha256::digest(fingerprint));
        cache.remember(
            &fingerprint,
            self.cache_key.as_deref(),
            self.cache_ttl,
            &mut || self.generate(&request),
        )
    }
    pub fn base64(&self) -> Result<String> {
        Ok(STANDARD.encode(self.generate_pdf_content()?))
    }
    pub fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        if self.disk_name.is_some() {
            return Err(Error::Invalid(
                "use save_on_disk with the selected disk adapter".into(),
            ));
        }
        if let Some(fake) = &self.recorder {
            return fake.record(
                testing::Operation::Saved(path.as_ref().to_string_lossy().into()),
                self,
                &self.request()?,
            );
        }
        std::fs::write(path, self.generate_pdf_content()?)?;
        Ok(())
    }
    pub fn save_on_disk(&self, disk: &mut dyn Disk, path: &str) -> Result<()> {
        if let Some(fake) = &self.recorder {
            return fake.record(
                testing::Operation::Saved(path.into()),
                self,
                &self.request()?,
            );
        }
        disk.put_with_visibility(path, &self.generate_pdf_content()?, self.visibility)?;
        Ok(())
    }
    pub fn to_response(&self) -> Result<Response> {
        let name = if self.document.name.is_empty() {
            "document.pdf"
        } else {
            &self.document.name
        };
        if name.chars().any(|character| character.is_control()) {
            return Err(Error::Invalid("control character in PDF filename".into()));
        }
        let fallback: String = name
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        let encoded: String = name
            .as_bytes()
            .iter()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() || b".-_".contains(byte) {
                    (*byte as char).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect();
        let bytes = if let Some(fake) = &self.recorder {
            fake.record(testing::Operation::Responded, self, &self.request()?)?;
            testing::dummy_pdf()?
        } else {
            self.generate_pdf_content()?
        };
        let mut response = Response::new(bytes);
        *response.headers_mut() = self.headers.clone();
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/pdf"),
        );
        response.headers_mut().insert(
            http::header::CONTENT_DISPOSITION,
            http::HeaderValue::from_str(&format!(
                "{}; filename=\"{fallback}\"; filename*=UTF-8''{encoded}",
                self.disposition
            ))
            .map_err(|_| Error::Invalid("invalid filename".into()))?,
        );
        Ok(response)
    }
    pub fn to_mail_attachment(&self) -> Result<Attachment> {
        Ok(Attachment {
            name: if self.document.name.is_empty() {
                "document.pdf".into()
            } else {
                self.document.name.clone()
            },
            mime: "application/pdf".into(),
            bytes: self.generate_pdf_content()?,
        })
    }
    pub fn queued(&self, path: impl Into<String>) -> Result<GeneratePdfJob> {
        if !self.processors.is_empty() {
            return Err(Error::Unsupported(
                "queued custom post-processors; use a worker adapter",
            ));
        }
        Ok(GeneratePdfJob {
            request: self.request()?,
            metadata: self.document.metadata.clone(),
            encryption: self.document.encryption.clone(),
            path: path.into(),
            disk: self.disk_name.clone(),
            visibility: self.visibility,
            driver: self.driver.cache_identity(),
            encrypter: self.encrypter.cache_identity(),
            then_jobs: vec![],
            catch_jobs: vec![],
        })
    }
    pub fn save_queued(
        &self,
        queue: &mut dyn Queue,
        queue_name: &str,
        path: impl Into<String>,
    ) -> Result<GeneratePdfJob> {
        let job = self.queued(path)?;
        if let Some(fake) = &self.recorder {
            fake.record(
                testing::Operation::Queued(job.path.clone()),
                self,
                &job.request,
            )?;
            return Ok(job);
        }
        job.dispatch(queue, queue_name)?;
        Ok(job)
    }
}

impl Responsable for PdfBuilder {
    fn to_response(&self) -> spatie_laravel_contracts::Result<Response> {
        self.to_response()
            .map_err(|error| spatie_laravel_contracts::Error::Backend(error.to_string()))
    }
}
impl Attachable for PdfBuilder {
    fn to_mail_attachment(&self) -> spatie_laravel_contracts::Result<Attachment> {
        self.to_mail_attachment()
            .map_err(|error| spatie_laravel_contracts::Error::Backend(error.to_string()))
    }
}

/// Serializable callbacks are named application jobs, not captured executable closures.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratePdfJob {
    pub request: RenderRequest,
    pub metadata: Option<PdfMetadata>,
    pub encryption: Option<PdfEncryption>,
    pub path: String,
    pub disk: Option<String>,
    pub visibility: Visibility,
    pub driver: String,
    pub encrypter: String,
    pub then_jobs: Vec<Job>,
    pub catch_jobs: Vec<Job>,
}
impl GeneratePdfJob {
    pub fn then(mut self, job: Job) -> Self {
        self.then_jobs.push(job);
        self
    }
    pub fn catch(mut self, job: Job) -> Self {
        self.catch_jobs.push(job);
        self
    }
    pub fn dispatch(&self, queue: &mut dyn Queue, name: &str) -> Result<()> {
        queue.push(
            name,
            Job {
                name: "pdf.generate".into(),
                payload: serde_json::to_value(self)?,
            },
        )?;
        Ok(())
    }
    pub fn handle(
        &self,
        driver: Arc<dyn PdfDriver>,
        disk: Option<&mut dyn Disk>,
        encrypter: Arc<dyn PdfEncrypter>,
    ) -> Result<()> {
        if driver.cache_identity() != self.driver {
            return Err(Error::Invalid(
                "queued PDF driver configuration does not match".into(),
            ));
        }
        if encrypter.cache_identity() != self.encrypter {
            return Err(Error::Invalid(
                "queued PDF encrypter configuration does not match".into(),
            ));
        }
        let mut builder = PdfBuilder::with_driver(driver).html(&self.request.html);
        builder.document.header_html = self.request.header_html.clone();
        builder.document.footer_html = self.request.footer_html.clone();
        builder.document.options = self.request.options.clone();
        builder.document.metadata = self.metadata.clone();
        builder.document.encryption = self.encryption.clone();
        builder.encrypter = encrypter;
        builder.visibility = self.visibility;
        match (&self.disk, disk) {
            (Some(_), Some(disk)) => builder.save_on_disk(disk, &self.path),
            (Some(_), None) => Err(Error::Invalid("queued PDF requires its named disk".into())),
            (None, _) => builder.save(&self.path),
        }
    }
    /// Call only after a successful handle. The worker owns retries and terminal failure.
    pub fn completed(&self, queue: &mut dyn Queue, name: &str) -> Result<()> {
        for job in &self.then_jobs {
            queue.push(name, job.clone())?;
        }
        Ok(())
    }
    /// Call only after retries are exhausted.
    pub fn failed(&self, queue: &mut dyn Queue, name: &str) -> Result<()> {
        for job in &self.catch_jobs {
            queue.push(name, job.clone())?;
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct PdfFactory {
    defaults: PdfBuilder,
    drivers: BTreeMap<String, Arc<dyn PdfDriver>>,
}
impl PdfFactory {
    pub fn new(defaults: PdfBuilder) -> Self {
        Self {
            defaults,
            drivers: BTreeMap::new(),
        }
    }
    pub fn defaults(&mut self, defaults: PdfBuilder) {
        self.defaults = defaults;
    }
    pub fn builder(&self) -> PdfBuilder {
        self.defaults.clone()
    }
    pub fn html(&self, html: impl Into<String>) -> PdfBuilder {
        self.builder().html(html)
    }
    pub fn view(&self, name: impl Into<String>, data: Value) -> PdfBuilder {
        self.builder().view(name, data)
    }
    pub fn register_driver(&mut self, name: impl Into<String>, driver: impl PdfDriver + 'static) {
        self.drivers.insert(name.into(), Arc::new(driver));
    }
    pub fn driver(&self, name: &str) -> Result<PdfBuilder> {
        let mut builder = self.builder();
        builder.driver = self
            .drivers
            .get(name)
            .ok_or_else(|| Error::Invalid(format!("unknown driver: {name}")))?
            .clone();
        Ok(builder)
    }
}

pub struct PdfServiceProvider {
    pub factory: PdfFactory,
}
impl ServiceProvider for PdfServiceProvider {
    fn register(&self, runtime: &mut dyn Runtime) -> spatie_laravel_contracts::Result<()> {
        runtime.config_mut().defaults(
            "pdf",
            json!({"driver": null, "cache": {"automatic": false, "ttl": 86400}}),
        )?;
        let mut factory = self.factory.clone();
        match runtime.config().get("pdf.driver") {
            None | Some(Value::Null) => {}
            Some(Value::String(name)) => {
                factory.defaults = factory
                    .driver(&name)
                    .map_err(|error| spatie_laravel_contracts::Error::Invalid(error.to_string()))?;
            }
            Some(_) => {
                return Err(spatie_laravel_contracts::Error::Invalid(
                    "pdf.driver must be a registered name or null".into(),
                ));
            }
        }
        factory.defaults.cache_enabled = runtime
            .config()
            .get("pdf.cache.automatic")
            .and_then(|value| value.as_bool())
            .unwrap_or(false);
        factory.defaults.cache_ttl = match runtime.config().get("pdf.cache.ttl") {
            Some(Value::Null) => None,
            Some(value) => Some(Duration::from_secs(value.as_u64().ok_or_else(|| {
                spatie_laravel_contracts::Error::Invalid(
                    "pdf.cache.ttl must be seconds or null".into(),
                )
            })?)),
            None => Some(Duration::from_secs(86400)),
        };
        instance(runtime.container_mut(), factory)
    }
}

/// Use `PdfFactory::builder` when an application sets defaults.
pub fn pdf(driver: impl PdfDriver + 'static) -> PdfBuilder {
    PdfBuilder::new(driver)
}
