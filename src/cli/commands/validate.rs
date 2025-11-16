//! XML validate command implementation
//!
//! Validates XML well-formedness and reports errors.

use crate::utils::Result;
use colored::*;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

/// Validation error information
#[derive(Debug)]
struct ValidationError {
    position: u64,
    line: usize,
    message: String,
}

/// Execute the validate command
///
/// # Arguments
///
/// * `file` - Optional path to XML file (uses stdin if None)
/// * `keep_going` - Continue validation on error
/// * `detailed` - Show detailed error messages
///
/// # Errors
///
/// Returns an error if the file cannot be read
pub fn execute(file: Option<PathBuf>, keep_going: bool, detailed: bool) -> Result<()> {
    let reader: Box<dyn BufRead> = match &file {
        Some(path) => {
            let f = File::open(path)?;
            Box::new(BufReader::new(f))
        }
        None => Box::new(BufReader::new(io::stdin())),
    };

    let file_name = file
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("<stdin>");

    let errors = validate_xml(reader, keep_going)?;

    let mut stdout = io::stdout();

    if errors.is_empty() {
        writeln!(
            stdout,
            "{} {}",
            "✓".green().bold(),
            format!("{} is well-formed XML", file_name).green()
        )?;
        Ok(())
    } else {
        writeln!(
            stdout,
            "{} {}",
            "✗".red().bold(),
            format!("{} has {} validation error(s)", file_name, errors.len()).red()
        )?;
        writeln!(stdout)?;

        for (i, error) in errors.iter().enumerate() {
            writeln!(stdout, "{} Error #{}", "→".red(), i + 1)?;
            writeln!(
                stdout,
                "  {} Line {}, Position {}",
                "Location:".bold(),
                error.line,
                error.position
            )?;
            writeln!(stdout, "  {} {}", "Message:".bold(), error.message)?;

            if detailed {
                writeln!(
                    stdout,
                    "  {} {}",
                    "Details:".bold(),
                    get_error_details(&error.message)
                )?;
            }

            writeln!(stdout)?;
        }

        // Return error to set non-zero exit code
        Err(crate::utils::XmlError::ValidationError(format!(
            "{} validation error(s) found",
            errors.len()
        )))
    }
}

/// Validate XML and collect all errors
fn validate_xml(reader: Box<dyn BufRead>, keep_going: bool) -> Result<Vec<ValidationError>> {
    let mut xml_reader = Reader::from_reader(reader);
    xml_reader.config_mut().trim_text(true);

    let mut buf = Vec::new();
    let mut errors = Vec::new();
    let mut element_stack = Vec::new();

    loop {
        match xml_reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,

            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                element_stack.push((name, xml_reader.buffer_position()));

                // Validate attributes
                for attr in e.attributes() {
                    if let Err(e) = attr {
                        errors.push(ValidationError {
                            position: xml_reader.buffer_position(),
                            line: estimate_line(&xml_reader),
                            message: format!("Invalid attribute: {}", e),
                        });

                        if !keep_going {
                            return Ok(errors);
                        }
                    }
                }
            }

            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();

                if let Some((start_name, _)) = element_stack.pop() {
                    if start_name != name {
                        errors.push(ValidationError {
                            position: xml_reader.buffer_position(),
                            line: estimate_line(&xml_reader),
                            message: format!(
                                "Mismatched closing tag: expected '</{}>', found '</{}>'",
                                start_name, name
                            ),
                        });

                        if !keep_going {
                            return Ok(errors);
                        }
                    }
                } else {
                    errors.push(ValidationError {
                        position: xml_reader.buffer_position(),
                        line: estimate_line(&xml_reader),
                        message: format!(
                            "Unexpected closing tag '</{}>': no matching opening tag",
                            name
                        ),
                    });

                    if !keep_going {
                        return Ok(errors);
                    }
                }
            }

            Ok(Event::Empty(e)) => {
                // Validate attributes
                for attr in e.attributes() {
                    if let Err(e) = attr {
                        errors.push(ValidationError {
                            position: xml_reader.buffer_position(),
                            line: estimate_line(&xml_reader),
                            message: format!("Invalid attribute: {}", e),
                        });

                        if !keep_going {
                            return Ok(errors);
                        }
                    }
                }
            }

            Err(e) => {
                errors.push(ValidationError {
                    position: xml_reader.buffer_position(),
                    line: estimate_line(&xml_reader),
                    message: format!("{}", e),
                });

                if !keep_going {
                    return Ok(errors);
                }
            }

            Ok(_) => {}
        }

        buf.clear();
    }

    // Check for unclosed tags
    if let Some((name, pos)) = element_stack.pop() {
        errors.push(ValidationError {
            position: pos,
            line: estimate_line(&xml_reader),
            message: format!("Unclosed element: '<{}>' has no matching closing tag", name),
        });
    }

    Ok(errors)
}

/// Estimate line number from buffer position
/// This is approximate since quick-xml doesn't track line numbers directly
fn estimate_line<R: BufRead>(reader: &Reader<R>) -> usize {
    // Very rough estimation - could be improved by counting newlines
    ((reader.buffer_position() / 80) + 1) as usize
}

/// Get detailed error explanation
fn get_error_details(message: &str) -> String {
    if message.contains("Mismatched closing tag") {
        "Opening and closing tags must have the same name. Check for typos or missing tags."
            .to_string()
    } else if message.contains("Unclosed element") {
        "Every opening tag must have a corresponding closing tag, or use self-closing syntax <tag/>.".to_string()
    } else if message.contains("Unexpected closing tag") {
        "This closing tag has no matching opening tag. Check for extra tags or incorrect nesting."
            .to_string()
    } else if message.contains("Invalid attribute") {
        "Attribute syntax is incorrect. Attributes must be in the form name=\"value\".".to_string()
    } else {
        "General XML parsing error. Check for invalid characters or malformed syntax.".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_validate_well_formed() {
        let xml = r#"<?xml version="1.0"?><root><child>text</child></root>"#;
        let cursor = Cursor::new(xml.as_bytes());
        let errors = validate_xml(Box::new(cursor), false).unwrap();

        assert!(errors.is_empty());
    }

    #[test]
    fn test_validate_mismatched_tags() {
        let xml = "<root><child>text</wrong></root>";
        let cursor = Cursor::new(xml.as_bytes());
        let errors = validate_xml(Box::new(cursor), true).unwrap();

        assert!(!errors.is_empty());
        // quick-xml reports this as an ill-formed document error
        assert!(errors[0].message.contains("child") || errors[0].message.contains("wrong"));
    }

    #[test]
    fn test_validate_unclosed_tag() {
        let xml = "<root><child>text</root>";
        let cursor = Cursor::new(xml.as_bytes());
        let errors = validate_xml(Box::new(cursor), true).unwrap();

        assert!(!errors.is_empty());
    }

    #[test]
    fn test_validate_unexpected_closing_tag() {
        let xml = "<root></child></root>";
        let cursor = Cursor::new(xml.as_bytes());
        let errors = validate_xml(Box::new(cursor), true).unwrap();

        assert!(!errors.is_empty());
        // quick-xml detects this as an error
        assert!(!errors.is_empty());
    }

    #[test]
    fn test_validate_keep_going() {
        let xml = "<root><a></b><c></d></root>";
        let cursor = Cursor::new(xml.as_bytes());
        let errors = validate_xml(Box::new(cursor), true).unwrap();

        // Should find multiple errors
        assert!(errors.len() >= 2);
    }

    #[test]
    fn test_validate_stop_on_first_error() {
        let xml = "<root><a></b><c></d></root>";
        let cursor = Cursor::new(xml.as_bytes());
        let errors = validate_xml(Box::new(cursor), false).unwrap();

        // Should find only first error
        assert_eq!(errors.len(), 1);
    }
}
