//! Application-owned rendering and byte output boundaries.
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub trait ViewRenderer: Send + Sync {
    fn render(&self, name: &str, data: &Value) -> Result<String>;
}

pub type Response = http::Response<Vec<u8>>;

pub trait Responsable {
    fn to_response(&self) -> Result<Response>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

pub trait Attachable {
    fn to_mail_attachment(&self) -> Result<Attachment>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Visibility {
    #[default]
    Private,
    Public,
}
