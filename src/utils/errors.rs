use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum XmlError {
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("XML parsing error: {0}")]
    ParseError(String),

    #[error("Quick-xml error: {0}")]
    QuickXml(#[from] quick_xml::Error),

    #[error("XMLTree error: {0}")]
    XmlTree(#[from] xmltree::ParseError),

    #[error("XPath error: {0}")]
    XPath(String),

    #[error("Node not found: {0}")]
    NodeNotFound(String),

    #[error("Invalid XPath expression: {0}")]
    InvalidXPath(String),

    #[error("Schema validation error: {0}")]
    ValidationError(String),

    #[error("Invalid schema: {0}")]
    InvalidSchema(String),

    #[error("XSLT transformation error: {0}")]
    XsltError(String),

    #[error("Namespace error: {0}")]
    NamespaceError(String),

    #[error("Encoding error: {0}")]
    EncodingError(String),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),

    #[error("Invalid attribute: {0}")]
    InvalidAttribute(String),

    #[error("Invalid element: {0}")]
    InvalidElement(String),

    #[error("Document is read-only")]
    ReadOnly,

    #[error("Unsupported operation: {0}")]
    UnsupportedOperation(String),

    #[error("MCP protocol error: {0}")]
    McpError(String),

    #[error("LSP protocol error: {0}")]
    LspError(String),

    #[error("{0}")]
    Custom(String),
}

pub type Result<T> = std::result::Result<T, XmlError>;

impl XmlError {
    pub fn custom<S: Into<String>>(msg: S) -> Self {
        XmlError::Custom(msg.into())
    }

    pub fn parse<S: Into<String>>(msg: S) -> Self {
        XmlError::ParseError(msg.into())
    }

    pub fn validation<S: Into<String>>(msg: S) -> Self {
        XmlError::ValidationError(msg.into())
    }

    pub fn xpath<S: Into<String>>(msg: S) -> Self {
        XmlError::XPath(msg.into())
    }

    pub fn xslt<S: Into<String>>(msg: S) -> Self {
        XmlError::XsltError(msg.into())
    }
}
