//! Quick-XML based streaming reader
//!
//! This module provides a streaming XML parser using quick-xml for operations that don't
//! require random access to the document tree. Optimized for:
//! - Viewing XML documents
//! - Formatting/pretty-printing
//! - Validation
//!
//! Memory usage is O(1) with respect to document size, making it suitable for large files.

use quick_xml::events::Event;
use quick_xml::Reader;
use std::io::BufRead;

use crate::models::types::XPathResult;
use crate::models::DocumentReader;
use crate::utils::{Result, XmlError};

/// Streaming XML reader using quick-xml
///
/// This reader processes XML documents in a streaming fashion without building
/// a complete DOM tree in memory. Suitable for large documents where memory
/// efficiency is important.
pub struct QuickXmlReader<R: BufRead> {
    reader: Reader<R>,
    version: String,
    encoding: String,
}

impl<R: BufRead> QuickXmlReader<R> {
    /// Create a new QuickXmlReader from a BufRead source
    ///
    /// # Arguments
    ///
    /// * `source` - A buffered reader providing XML data
    ///
    /// # Returns
    ///
    /// A new QuickXmlReader instance
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use std::io::Cursor;
    /// use xml::readers::quick::QuickXmlReader;
    ///
    /// let xml = r#"<?xml version="1.0"?><root/>"#;
    /// let cursor = Cursor::new(xml.as_bytes());
    /// let reader = QuickXmlReader::new(cursor);
    /// ```
    pub fn new(source: R) -> Self {
        let mut reader = Reader::from_reader(source);
        reader.config_mut().trim_text(true);

        Self {
            reader,
            version: "1.0".to_string(),
            encoding: "UTF-8".to_string(),
        }
    }

    /// Parse and extract document metadata (version, encoding)
    ///
    /// This method scans the XML declaration to extract version and encoding information.
    /// Must be called before other operations.
    ///
    /// # Errors
    ///
    /// Returns an error if XML parsing fails
    pub fn parse_metadata(&mut self) -> Result<()> {
        let mut buf = Vec::new();

        loop {
            buf.clear();
            match self.reader.read_event_into(&mut buf) {
                Ok(Event::Decl(decl)) => {
                    // Extract version
                    if let Ok(version) = decl.version() {
                        self.version = String::from_utf8_lossy(version.as_ref()).to_string();
                    }

                    // Extract encoding
                    if let Some(encoding) = decl.encoding() {
                        if let Ok(enc) = encoding {
                            self.encoding = String::from_utf8_lossy(enc.as_ref()).to_string();
                        }
                    }
                    break;
                }
                Ok(Event::Eof) => break,
                Ok(_) => break, // Stop at first non-declaration event
                Err(e) => {
                    return Err(XmlError::ParseError(format!(
                        "Failed to parse XML declaration: {}",
                        e
                    )))
                }
            }
        }

        Ok(())
    }

    /// Get a reference to the underlying quick-xml Reader
    ///
    /// Useful for custom streaming operations not covered by the standard API.
    pub fn inner(&mut self) -> &mut Reader<R> {
        &mut self.reader
    }
}

impl<R: BufRead> DocumentReader for QuickXmlReader<R> {
    fn version(&self) -> &str {
        &self.version
    }

    fn encoding(&self) -> &str {
        &self.encoding
    }

    fn evaluate_xpath(&self, _xpath: &str) -> Result<XPathResult> {
        // QuickXmlReader is for streaming only; XPath requires tree-based reader
        Err(XmlError::UnsupportedOperation(
            "XPath queries require a tree-based reader. Use TreeReader instead.".to_string(),
        ))
    }

    fn root_element_name(&self) -> Option<String> {
        // For streaming reader, we'd need to parse to find the root element
        // This is not implemented yet as it's not required for Phase 1 commands
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_new_reader() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?><root/>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let reader = QuickXmlReader::new(cursor);

        assert_eq!(reader.version(), "1.0");
        assert_eq!(reader.encoding(), "UTF-8");
    }

    #[test]
    fn test_parse_metadata() {
        let xml = r#"<?xml version="1.1" encoding="ISO-8859-1"?><root/>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let mut reader = QuickXmlReader::new(cursor);

        reader.parse_metadata().unwrap();

        assert_eq!(reader.version(), "1.1");
        assert_eq!(reader.encoding(), "ISO-8859-1");
    }

    #[test]
    fn test_parse_metadata_no_declaration() {
        let xml = r#"<root/>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let mut reader = QuickXmlReader::new(cursor);

        reader.parse_metadata().unwrap();

        // Should use defaults
        assert_eq!(reader.version(), "1.0");
        assert_eq!(reader.encoding(), "UTF-8");
    }

    #[test]
    fn test_xpath_not_supported() {
        let xml = r#"<?xml version="1.0"?><root/>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let reader = QuickXmlReader::new(cursor);

        let result = reader.evaluate_xpath("//root");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            XmlError::UnsupportedOperation(_)
        ));
    }
}
