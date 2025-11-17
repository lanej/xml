//! LSP utility functions.

use tower_lsp::lsp_types::{Position, Range};

/// Convert a byte offset to LSP Position.
///
/// LSP positions are 0-indexed line and character (UTF-16 code units).
pub fn offset_to_position(content: &str, offset: usize) -> Position {
    let mut line = 0;
    let mut character = 0;

    for (i, ch) in content.char_indices() {
        if i >= offset {
            break;
        }

        if ch == '\n' {
            line += 1;
            character = 0;
        } else {
            // LSP uses UTF-16 code units
            character += ch.len_utf16() as u32;
        }
    }

    Position { line, character }
}

/// Convert LSP Position to byte offset.
pub fn position_to_offset(content: &str, position: Position) -> Option<usize> {
    let mut current_line = 0;
    let mut current_character = 0;

    for (offset, ch) in content.char_indices() {
        if current_line == position.line && current_character == position.character {
            return Some(offset);
        }

        if ch == '\n' {
            current_line += 1;
            current_character = 0;
        } else {
            current_character += ch.len_utf16() as u32;
        }
    }

    // Handle end of file
    if current_line == position.line && current_character == position.character {
        Some(content.len())
    } else {
        None
    }
}

/// Create an LSP Range from line/column positions.
pub fn make_range(start_line: u32, start_char: u32, end_line: u32, end_char: u32) -> Range {
    Range {
        start: Position {
            line: start_line,
            character: start_char,
        },
        end: Position {
            line: end_line,
            character: end_char,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_offset_to_position_simple() {
        let content = "hello\nworld";
        assert_eq!(
            offset_to_position(content, 0),
            Position {
                line: 0,
                character: 0
            }
        );
        assert_eq!(
            offset_to_position(content, 6),
            Position {
                line: 1,
                character: 0
            }
        );
        assert_eq!(
            offset_to_position(content, 7),
            Position {
                line: 1,
                character: 1
            }
        );
    }

    #[test]
    fn test_position_to_offset_simple() {
        let content = "hello\nworld";
        assert_eq!(
            position_to_offset(
                content,
                Position {
                    line: 0,
                    character: 0
                }
            ),
            Some(0)
        );
        assert_eq!(
            position_to_offset(
                content,
                Position {
                    line: 1,
                    character: 0
                }
            ),
            Some(6)
        );
        assert_eq!(
            position_to_offset(
                content,
                Position {
                    line: 1,
                    character: 5
                }
            ),
            Some(11)
        );
    }

    #[test]
    fn test_make_range() {
        let range = make_range(0, 0, 1, 5);
        assert_eq!(range.start.line, 0);
        assert_eq!(range.start.character, 0);
        assert_eq!(range.end.line, 1);
        assert_eq!(range.end.character, 5);
    }
}
