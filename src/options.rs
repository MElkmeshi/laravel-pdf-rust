use crate::{Error, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Unit {
    Pixel,
    Inch,
    Centimeter,
    #[default]
    Millimeter,
}

impl Unit {
    pub fn suffix(self) -> &'static str {
        match self {
            Self::Pixel => "px",
            Self::Inch => "in",
            Self::Centimeter => "cm",
            Self::Millimeter => "mm",
        }
    }
    pub fn inches(self, value: f64) -> f64 {
        value
            * match self {
                Self::Pixel => 1.0 / 96.0,
                Self::Inch => 1.0,
                Self::Centimeter => 1.0 / 2.54,
                Self::Millimeter => 1.0 / 25.4,
            }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    Letter,
    Legal,
    Tabloid,
    Ledger,
    A0,
    A1,
    A2,
    A3,
    A4,
    A5,
    A6,
}

impl Format {
    pub fn inches(self) -> (f64, f64) {
        match self {
            Self::Letter => (8.5, 11.0),
            Self::Legal => (8.5, 14.0),
            Self::Tabloid => (11.0, 17.0),
            Self::Ledger => (17.0, 11.0),
            Self::A0 => (33.1, 46.8),
            Self::A1 => (23.4, 33.1),
            Self::A2 => (16.54, 23.4),
            Self::A3 => (11.7, 16.54),
            Self::A4 => (8.27, 11.7),
            Self::A5 => (5.83, 8.27),
            Self::A6 => (4.13, 5.83),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PaperSize {
    pub width: f64,
    pub height: f64,
    pub unit: Unit,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Margins {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
    pub unit: Unit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Readiness {
    pub expression: String,
    pub timeout_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PdfOptions {
    pub format: Option<Format>,
    pub paper_size: Option<PaperSize>,
    pub margins: Option<Margins>,
    pub orientation: Orientation,
    pub scale: Option<f64>,
    pub page_ranges: Option<String>,
    pub tagged: bool,
    pub document_outline: bool,
    pub readiness: Option<Readiness>,
    /// Serializable Puppeteer options. Explicit values override mapped formatting.
    pub browser_options: std::collections::BTreeMap<String, serde_json::Value>,
}

impl PdfOptions {
    pub fn validate(&self) -> Result<()> {
        if let Some(paper) = self.paper_size {
            for value in [paper.width, paper.height] {
                if !value.is_finite() || value <= 0.0 {
                    return Err(Error::Invalid(
                        "paper dimensions must be finite and positive".into(),
                    ));
                }
            }
        }
        if let Some(margins) = self.margins {
            for value in [margins.top, margins.right, margins.bottom, margins.left] {
                if !value.is_finite() || value < 0.0 {
                    return Err(Error::Invalid(
                        "margins must be finite and nonnegative".into(),
                    ));
                }
            }
        }
        if let Some(scale) = self.scale
            && (!scale.is_finite() || !(0.1..=2.0).contains(&scale))
        {
            return Err(Error::Invalid("scale must be between 0.1 and 2.0".into()));
        }
        if let Some(ranges) = &self.page_ranges {
            if ranges.trim().is_empty() {
                return Err(Error::Invalid("empty page ranges".into()));
            }
            for range in ranges.split(',') {
                let values = range
                    .trim()
                    .split('-')
                    .map(str::parse::<u32>)
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .map_err(|_| Error::Invalid("invalid page range".into()))?;
                if values.is_empty()
                    || values.len() > 2
                    || values.contains(&0)
                    || (values.len() == 2 && values[0] > values[1])
                {
                    return Err(Error::Invalid("invalid page range".into()));
                }
            }
        }
        if let Some(ready) = &self.readiness
            && (ready.expression.trim().is_empty() || ready.timeout_ms == 0)
        {
            return Err(Error::Invalid(
                "readiness requires an expression and positive timeout".into(),
            ));
        }
        Ok(())
    }
    pub fn dimensions_inches(&self) -> (f64, f64) {
        self.paper_size
            .map(|paper| {
                (
                    paper.unit.inches(paper.width),
                    paper.unit.inches(paper.height),
                )
            })
            .unwrap_or_else(|| self.format.unwrap_or(Format::Letter).inches())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub creator: Option<String>,
    pub creation_date: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Permission {
    Annotate,
    Assemble,
    Copy,
    Extract,
    FillForms,
    Modify,
    Print,
    PrintHighResolution,
}

/// Contains secrets. Debug deliberately omits them; queue serialization does not.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfEncryption {
    pub user_password: String,
    pub owner_password: Option<String>,
    pub permissions: Option<Vec<Permission>>,
}
impl std::fmt::Debug for PdfEncryption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PdfEncryption")
            .field("permissions", &self.permissions)
            .finish_non_exhaustive()
    }
}
