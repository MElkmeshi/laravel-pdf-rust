use crate::{drivers::PdfDriver, *};
use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::{cache::Repository, queue::Job};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, sync::Arc, time::Duration};

mod output;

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

#[derive(Clone)]
pub struct DefaultPdfCache {
    pub store: Repository,
    pub prefix: String,
}
#[derive(Clone)]
pub struct PdfBuilder {
    pub document: PdfDocument,
    pub(crate) driver: Arc<dyn PdfDriver>,
    pub(crate) encrypter: Arc<dyn PdfEncrypter>,
    processors: Vec<Arc<dyn PdfPostProcessor>>,
    cache: Option<DefaultPdfCache>,
    pub(crate) cache_config: PdfCacheConfig,
    cache_enabled: Option<bool>,
    cache_ttl: Option<Duration>,
    cache_key: Option<String>,
    headers: http::HeaderMap,
    disposition: &'static str,
    pub(crate) disk_name: Option<String>,
    recorder: Option<testing::PdfFake>,
    dispatch: crate::queue::DispatchPdf,
    connection: Option<String>,
    queue: Option<String>,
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
            encrypter: Arc::new(DefaultPdfEncrypter),
            processors: vec![],
            cache: None,
            cache_config: PdfCacheConfig::default(),
            cache_enabled: None,
            cache_ttl: None,
            cache_key: None,
            headers: http::HeaderMap::new(),
            disposition: "inline",
            disk_name: None,
            recorder: None,
            dispatch: crate::queue::dispatch::<GeneratePdfJob>,
            connection: None,
            queue: None,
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
    pub fn cache_store(mut self, cache: DefaultPdfCache) -> Self {
        self.cache = Some(cache);
        self
    }
    pub fn cache(mut self) -> Self {
        self.cache_enabled = Some(true);
        self
    }
    pub fn cache_for(mut self, ttl: Duration) -> Self {
        self.cache_enabled = Some(true);
        self.cache_ttl = Some(ttl);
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
        self.cache_enabled = Some(true);
        self.cache_key = Some(key.into());
        self
    }
    pub fn dont_cache(mut self) -> Self {
        self.cache_enabled = Some(false);
        self
    }
    pub fn disk(mut self, name: impl Into<String>) -> Self {
        self.disk_name = Some(name.into());
        self
    }
    pub fn fake(mut self, fake: &testing::PdfFake) -> Self {
        self.recorder = Some(fake.clone());
        self
    }
    fn render_view(&self, view: &Option<View>, html: &Option<String>) -> Result<Option<String>> {
        match view {
            Some(view) => Ok(Some(
                laravel::view::view(&view.name, view.data.clone())
                    .render()?
                    .into_string(),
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
    pub async fn generate_pdf_content(&self) -> Result<Vec<u8>> {
        let request = self.request()?;
        if let Some(fake) = &self.recorder {
            fake.record(testing::Operation::Generated, self, &request)?;
            return testing::dummy_pdf();
        }
        let cache = if self.cache_enabled.unwrap_or(self.cache_config.automatic) {
            Some(match &self.cache {
                Some(cache) => cache.clone(),
                None => DefaultPdfCache {
                    store: match &self.cache_config.store {
                        Some(name) => laravel::cache::store(name)?,
                        None => laravel::cache::manager().default_store()?,
                    },
                    prefix: self.cache_config.prefix.clone(),
                },
            })
        } else {
            None
        };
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
        let key = cache.as_ref().map(|cache| {
            format!(
                "{}:{}",
                cache.prefix,
                self.cache_key.as_deref().unwrap_or(&fingerprint)
            )
        });
        if let (Some(cache), Some(key)) = (&cache, &key)
            && let Some(encoded) = cache.store.get::<String>(key).await?
        {
            return STANDARD
                .decode(encoded)
                .map_err(|_| Error::Invalid("invalid cached PDF encoding".into()));
        }
        let builder = self.clone();
        let bytes = tokio::task::spawn_blocking(move || builder.generate(&request))
            .await
            .map_err(|error| Error::Backend(error.to_string()))??;
        if let (Some(cache), Some(key)) = (&cache, &key) {
            cache
                .store
                .put(
                    key,
                    STANDARD.encode(&bytes),
                    self.cache_ttl.unwrap_or(self.cache_config.ttl),
                )
                .await?;
        }
        Ok(bytes)
    }
    pub async fn base64(&self) -> Result<String> {
        Ok(STANDARD.encode(self.generate_pdf_content().await?))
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
            driver: self.driver.cache_identity(),
            encrypter: self.encrypter.cache_identity(),
        })
    }
    pub async fn save_queued(
        &self,
        queue_name: &str,
        path: impl Into<String>,
    ) -> Result<GeneratePdfJob> {
        self.clone().on_queue(queue_name).enqueue(path).await
    }

    /// Select an application job wrapping the serializable PDF payload.
    /// Its native `#[job]` options, handler, and failure hook belong to the application.
    pub fn job<J: Job + From<GeneratePdfJob>>(mut self) -> Self {
        self.dispatch = crate::queue::dispatch::<J>;
        self
    }

    pub fn on_connection(mut self, connection: impl Into<String>) -> Self {
        self.connection = Some(connection.into());
        self
    }

    pub fn on_queue(mut self, queue: impl Into<String>) -> Self {
        self.queue = Some(queue.into());
        self
    }

    /// Dispatch using the selected job's native queue defaults unless explicitly overridden.
    pub async fn enqueue(&self, path: impl Into<String>) -> Result<GeneratePdfJob> {
        let job = self.queued(path)?;
        if let Some(fake) = &self.recorder {
            fake.record(
                testing::Operation::Queued(job.path.clone()),
                self,
                &job.request,
            )?;
            return Ok(job);
        }
        (self.dispatch)(job.clone(), self.connection.clone(), self.queue.clone()).await?;
        Ok(job)
    }
}

/// Use `PdfFactory::builder` when an application sets defaults.
pub fn pdf(driver: impl PdfDriver + 'static) -> PdfBuilder {
    PdfBuilder::new(driver)
}
