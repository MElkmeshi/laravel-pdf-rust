#![doc = include_str!("../README.md")]

mod builder;
pub mod config;
pub mod drivers;
mod factory;
mod options;
mod processing;
mod queue;
pub mod testing;

#[cfg(doctest)]
mod doc_examples;

pub use builder::*;
pub use config::{PdfCacheConfig, PdfConfig};
pub use factory::{PdfFactory, service_provider};
pub use options::*;
pub use processing::{DefaultPdfEncrypter, PdfEncrypter, PdfPostProcessor, decrypt, decrypt_file};
pub use queue::GeneratePdfJob;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid PDF input: {0}")]
    Invalid(String),
    #[error("driver does not support {0}")]
    Unsupported(&'static str),
    #[error("PDF operation timed out")]
    Timeout,
    #[error("PDF backend failed: {0}")]
    Backend(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("framework operation failed: {0}")]
    Framework(laravel::Error),
    #[error(transparent)]
    Pdf(#[from] lopdf::Error),
}

impl From<laravel::Error> for Error {
    fn from(error: laravel::Error) -> Self {
        Self::Framework(error)
    }
}

pub const PAGE_BREAK: &str = "<div style=\"page-break-after: always;\"></div>";
pub const PAGE_NUMBER: &str = "<span class=\"pageNumber\"></span>";
pub const TOTAL_PAGES: &str = "<span class=\"totalPages\"></span>";

/// Inline bytes explicitly loaded by the application. No implicit URL or file access.
pub fn inlined_image(bytes: &[u8], mime: &str) -> Result<String> {
    use base64::Engine;
    if !matches!(
        mime,
        "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/svg+xml"
    ) {
        return Err(Error::Invalid("unsupported image MIME type".into()));
    }
    Ok(format!(
        "<img src=\"data:{mime};base64,{}\">",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}
