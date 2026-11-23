// Application fixtures for executable documentation, not package APIs.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spatie_laravel_contracts::output::{Attachment, ViewRenderer};
use spatie_pdf::{
    PdfBuilder, PdfFactory, Result,
    testing::{FakeDriver, PdfFake},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct Invoice {
    pub id: u64,
    pub company: String,
}

impl Invoice {
    pub fn factory() -> Self {
        Self {
            id: 123,
            company: "Acme Corp".into(),
        }
    }
    pub fn create(self) -> Self {
        self
    }
    pub fn is_landscape(&self) -> bool {
        true
    }
    pub fn has_letterhead(&self) -> bool {
        true
    }
}

#[derive(Clone, Serialize)]
pub struct Report;
impl Report {
    pub fn is_compact(&self) -> bool {
        false
    }
}

pub struct Views;
impl ViewRenderer for Views {
    fn render(&self, name: &str, data: &Value) -> spatie_laravel_contracts::Result<String> {
        Ok(match name {
            "view-with-multiple-pages" => format!(
                "<div>Page 1</div>{}<div>Page 2</div>",
                spatie_pdf::PAGE_BREAK
            ),
            "footer-view" => format!(
                "<div>This is page {} of {}</div>",
                spatie_pdf::PAGE_NUMBER,
                spatie_pdf::TOTAL_PAGES
            ),
            _ => format!(
                "<h1>{name}</h1><p>Your total for April is $10.00</p><p>Your total for May is $20.00</p><p>Total: test</p>{data}"
            ),
        })
    }
}

pub fn setup() -> (PdfFactory, PdfFake) {
    let fake = PdfFake::default();
    let pdf =
        PdfFactory::new(
            PdfBuilder::new(FakeDriver)
                .views(Views)
                .cache_store(spatie_pdf::DefaultPdfCache {
                    store: std::sync::Arc::new(
                        spatie_laravel_standin::adapters::MemoryCache::default(),
                    ),
                    prefix: "pdf-docs".into(),
                })
                .fake(&fake),
        );
    (pdf, fake)
}

pub struct Notifiable;

#[derive(Default)]
pub struct MailMessage {
    pub subject: String,
    pub line: String,
    pub attachments: Vec<Attachment>,
}

impl MailMessage {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn subject(mut self, subject: &str) -> Self {
        self.subject = subject.into();
        self
    }
    pub fn line(mut self, line: &str) -> Self {
        self.line = line.into();
        self
    }
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }
}

pub fn protected_pdf() -> Result<Vec<u8>> {
    PdfBuilder::new(FakeDriver)
        .encrypt(spatie_pdf::PdfEncryption {
            user_password: "open-sesame".into(),
            owner_password: None,
            permissions: None,
        })
        .generate_pdf_content()
}
