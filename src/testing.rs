use crate::{Error, PdfBuilder, PdfDocument, RenderRequest, Result, drivers::PdfDriver};
use lopdf::{Document, dictionary};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Generated,
    Saved(String),
    Responded,
    Queued(String),
}
#[derive(Debug, Clone)]
pub struct RecordedPdf {
    pub operation: Operation,
    pub document: PdfDocument,
    pub request: RenderRequest,
    pub download: bool,
}
#[derive(Debug, Clone, Default)]
pub struct PdfFake {
    records: Arc<Mutex<Vec<RecordedPdf>>>,
}
impl PdfFake {
    pub(crate) fn record(
        &self,
        operation: Operation,
        builder: &PdfBuilder,
        request: &RenderRequest,
    ) -> Result<()> {
        self.records
            .lock()
            .map_err(|_| Error::Backend("PDF fake lock poisoned".into()))?
            .push(RecordedPdf {
                operation,
                document: builder.document.clone(),
                request: request.clone(),
                download: builder.is_download(),
            });
        Ok(())
    }
    pub fn records(&self) -> Vec<RecordedPdf> {
        self.records.lock().expect("PDF fake lock poisoned").clone()
    }
    pub fn assert_saved(&self, predicate: impl Fn(&RecordedPdf, &str) -> bool) {
        assert!(self.records().iter().any(|record| matches!(&record.operation, Operation::Saved(path) if predicate(record, path))), "no matching saved PDF");
    }
    pub fn assert_responded_with_pdf(&self, predicate: impl Fn(&RecordedPdf) -> bool) {
        assert!(
            self.records()
                .iter()
                .any(|record| record.operation == Operation::Responded && predicate(record)),
            "no matching PDF response"
        );
    }
    pub fn assert_queued(&self, predicate: impl Fn(&RecordedPdf, &str) -> bool) {
        assert!(self.records().iter().any(|record| matches!(&record.operation, Operation::Queued(path) if predicate(record, path))), "no matching queued PDF");
    }
    pub fn assert_not_queued(&self) {
        assert!(
            !self
                .records()
                .iter()
                .any(|record| matches!(record.operation, Operation::Queued(_))),
            "a PDF was queued"
        );
    }
    pub fn assert_view_is(&self, name: &str) {
        assert!(
            self.records().iter().any(|record| record
                .document
                .view
                .as_ref()
                .is_some_and(|view| view.name == name)),
            "no matching view"
        );
    }
    pub fn assert_view_has(&self, key: &str, value: &serde_json::Value) {
        assert!(
            self.records().iter().any(|record| record
                .document
                .view
                .as_ref()
                .is_some_and(|view| view.data.get(key) == Some(value))),
            "no matching view data"
        );
    }
    pub fn assert_see(&self, strings: &[&str]) {
        assert!(
            self.records()
                .iter()
                .any(|record| strings.iter().all(|text| [
                    &record.request.html,
                    record.request.header_html.as_deref().unwrap_or_default(),
                    record.request.footer_html.as_deref().unwrap_or_default()
                ]
                .iter()
                .any(|html| html.contains(text)))),
            "no PDF contains all strings"
        );
    }
    pub fn assert_dont_see(&self, text: &str) {
        assert!(
            self.records().iter().all(|record| [
                &record.request.html,
                record.request.header_html.as_deref().unwrap_or_default(),
                record.request.footer_html.as_deref().unwrap_or_default()
            ]
            .iter()
            .all(|html| !html.contains(text))),
            "PDF contains unexpected text"
        );
    }
    pub fn assert_browser_options(
        &self,
        predicate: impl Fn(&std::collections::BTreeMap<String, serde_json::Value>) -> bool,
    ) {
        assert!(
            self.records()
                .iter()
                .any(|record| predicate(&record.request.options.browser_options)),
            "no matching browser options"
        );
    }
}

#[derive(Clone, Default)]
pub struct FakeDriver;
impl PdfDriver for FakeDriver {
    fn generate_pdf(&self, _request: &RenderRequest) -> Result<Vec<u8>> {
        dummy_pdf()
    }
    fn cache_identity(&self) -> String {
        "fake-v1".into()
    }
    fn supports_readiness(&self) -> bool {
        true
    }
}

pub fn dummy_pdf() -> Result<Vec<u8>> {
    let mut document = Document::with_version("1.7");
    let pages = document.new_object_id();
    let page = document.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()] });
    document.objects.insert(
        pages,
        dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }.into(),
    );
    let catalog = document.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    document.trailer.set("Root", catalog);
    let mut bytes = Vec::new();
    document.save_to(&mut bytes)?;
    Ok(bytes)
}
