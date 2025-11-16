//! XML view command implementation
//!
//! Displays XML documents with optional formatting and syntax highlighting.

use crate::cli::args::ColorOption;
use crate::readers::quick::QuickXmlReader;
use crate::utils::Result;
use colored::*;
use quick_xml::events::Event;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

/// Execute the view command
///
/// # Arguments
///
/// * `file` - Optional path to XML file (uses stdin if None)
/// * `pretty` - Whether to pretty-print the output
/// * `color` - Color output option
/// * `line_numbers` - Whether to show line numbers
///
/// # Errors
///
/// Returns an error if the file cannot be read or XML is malformed
pub fn execute(
    file: Option<PathBuf>,
    pretty: bool,
    color: ColorOption,
    line_numbers: bool,
) -> Result<()> {
    let use_color = should_use_color(&color);

    let reader: Box<dyn BufRead> = match file {
        Some(path) => {
            let file = File::open(&path)?;
            Box::new(BufReader::new(file))
        }
        None => Box::new(BufReader::new(io::stdin())),
    };

    if pretty {
        view_pretty(reader, use_color, line_numbers)
    } else {
        view_raw(reader, use_color, line_numbers)
    }
}

/// Determine if color should be used based on option and terminal support
fn should_use_color(option: &ColorOption) -> bool {
    match option {
        ColorOption::Always => true,
        ColorOption::Never => false,
        ColorOption::Auto => atty::is(atty::Stream::Stdout),
    }
}

/// View XML without formatting
fn view_raw(reader: Box<dyn BufRead>, use_color: bool, line_numbers: bool) -> Result<()> {
    let mut stdout = io::stdout();
    let mut line_num = 1;

    for line in reader.lines() {
        let line = line?;

        if line_numbers {
            write!(stdout, "{:6} | ", line_num)?;
            line_num += 1;
        }

        if use_color {
            writeln!(stdout, "{}", colorize_xml(&line))?;
        } else {
            writeln!(stdout, "{}", line)?;
        }
    }

    stdout.flush()?;
    Ok(())
}

/// View XML with pretty-printing
fn view_pretty(reader: Box<dyn BufRead>, use_color: bool, line_numbers: bool) -> Result<()> {
    let mut xml_reader = QuickXmlReader::new(reader);
    let mut buf = Vec::new();
    let mut stdout = io::stdout();
    let mut indent_level = 0;
    let mut line_num = 1;

    loop {
        match xml_reader.inner().read_event_into(&mut buf) {
            Ok(Event::Eof) => break,

            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let attrs = format_attributes(&e);

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                write!(stdout, "{}", "  ".repeat(indent_level))?;

                if use_color {
                    write!(stdout, "{}", "<".bright_blue())?;
                    write!(stdout, "{}", name.bright_green())?;
                    if !attrs.is_empty() {
                        write!(stdout, " {}", attrs)?;
                    }
                    writeln!(stdout, "{}", ">".bright_blue())?;
                } else {
                    writeln!(stdout, "<{}{}>", name, attrs)?;
                }

                indent_level += 1;
            }

            Ok(Event::End(e)) => {
                indent_level = indent_level.saturating_sub(1);
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                write!(stdout, "{}", "  ".repeat(indent_level))?;

                if use_color {
                    write!(stdout, "{}", "</".bright_blue())?;
                    write!(stdout, "{}", name.bright_green())?;
                    writeln!(stdout, "{}", ">".bright_blue())?;
                } else {
                    writeln!(stdout, "</{}>", name)?;
                }
            }

            Ok(Event::Empty(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let attrs = format_attributes(&e);

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                write!(stdout, "{}", "  ".repeat(indent_level))?;

                if use_color {
                    write!(stdout, "{}", "<".bright_blue())?;
                    write!(stdout, "{}", name.bright_green())?;
                    if !attrs.is_empty() {
                        write!(stdout, " {}", attrs)?;
                    }
                    writeln!(stdout, "{}", "/>".bright_blue())?;
                } else {
                    writeln!(stdout, "<{}{}/>", name, attrs)?;
                }
            }

            Ok(Event::Text(e)) => {
                let text = e.unescape()?;
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    if line_numbers {
                        write!(stdout, "{:6} | ", line_num)?;
                        line_num += 1;
                    }

                    write!(stdout, "{}", "  ".repeat(indent_level))?;

                    if use_color {
                        writeln!(stdout, "{}", trimmed.white())?;
                    } else {
                        writeln!(stdout, "{}", trimmed)?;
                    }
                }
            }

            Ok(Event::Comment(e)) => {
                let comment = String::from_utf8_lossy(&e);

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                write!(stdout, "{}", "  ".repeat(indent_level))?;

                if use_color {
                    writeln!(stdout, "{}", format!("<!--{}-->", comment).bright_black())?;
                } else {
                    writeln!(stdout, "<!--{}-->", comment)?;
                }
            }

            Ok(Event::Decl(e)) => {
                let version = e
                    .version()
                    .ok()
                    .map(|v| String::from_utf8_lossy(&v).to_string());
                let encoding = e
                    .encoding()
                    .and_then(|r| r.ok())
                    .map(|e| String::from_utf8_lossy(&e).to_string());

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                if use_color {
                    write!(stdout, "{}", "<?xml".bright_magenta())?;
                    if let Some(ver) = version {
                        write!(stdout, " {}=\"{}\"", "version".yellow(), ver)?;
                    }
                    if let Some(enc) = encoding {
                        write!(stdout, " {}=\"{}\"", "encoding".yellow(), enc)?;
                    }
                    writeln!(stdout, "{}", "?>".bright_magenta())?;
                } else {
                    write!(stdout, "<?xml")?;
                    if let Some(ver) = version {
                        write!(stdout, " version=\"{}\"", ver)?;
                    }
                    if let Some(enc) = encoding {
                        write!(stdout, " encoding=\"{}\"", enc)?;
                    }
                    writeln!(stdout, "?>")?;
                }
            }

            Ok(Event::CData(e)) => {
                let cdata = String::from_utf8_lossy(&e);

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                write!(stdout, "{}", "  ".repeat(indent_level))?;

                if use_color {
                    writeln!(stdout, "{}", format!("<![CDATA[{}]]>", cdata).cyan())?;
                } else {
                    writeln!(stdout, "<![CDATA[{}]]>", cdata)?;
                }
            }

            Ok(Event::PI(e)) => {
                let pi = String::from_utf8_lossy(&e);

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                write!(stdout, "{}", "  ".repeat(indent_level))?;

                if use_color {
                    writeln!(stdout, "{}", format!("<?{}?>", pi).bright_magenta())?;
                } else {
                    writeln!(stdout, "<?{}?>", pi)?;
                }
            }

            Ok(Event::DocType(e)) => {
                let doctype = String::from_utf8_lossy(&e);

                if line_numbers {
                    write!(stdout, "{:6} | ", line_num)?;
                    line_num += 1;
                }

                if use_color {
                    writeln!(
                        stdout,
                        "{}",
                        format!("<!DOCTYPE {}>", doctype).bright_black()
                    )?;
                } else {
                    writeln!(stdout, "<!DOCTYPE {}>", doctype)?;
                }
            }

            Err(e) => {
                return Err(crate::utils::XmlError::ParseError(format!(
                    "Error at position {}: {}",
                    xml_reader.inner().buffer_position(),
                    e
                )));
            }
        }

        buf.clear();
    }

    stdout.flush()?;
    Ok(())
}

/// Format attributes for display
fn format_attributes(element: &quick_xml::events::BytesStart) -> String {
    element
        .attributes()
        .filter_map(|a| a.ok())
        .map(|a| {
            let key = String::from_utf8_lossy(a.key.as_ref());
            let value = String::from_utf8_lossy(&a.value);
            format!("{}=\"{}\"", key.yellow(), value)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Simple XML colorization for raw mode
fn colorize_xml(line: &str) -> String {
    // Very basic colorization - can be enhanced later
    if line.trim_start().starts_with("<!--") {
        line.bright_black().to_string()
    } else if line.trim_start().starts_with("<?") {
        line.bright_magenta().to_string()
    } else if line.trim_start().starts_with('<') {
        line.bright_blue().to_string()
    } else {
        line.white().to_string()
    }
}
