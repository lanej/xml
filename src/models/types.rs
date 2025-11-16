/// Type of XML node
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    /// Element node (e.g., `<book>`)
    Element,
    /// Text node
    Text,
    /// Comment node (e.g., `<!-- comment -->`)
    Comment,
    /// Processing instruction (e.g., `<?xml-stylesheet?>`)
    ProcessingInstruction,
    /// CDATA section (e.g., `<![CDATA[...]]>`)
    CData,
}

/// Result of an XPath query evaluation
#[derive(Debug, Clone, PartialEq)]
pub enum XPathResult {
    /// Node set result
    NodeSet(Vec<String>), // Simplified: store serialized nodes
    /// String result
    String(String),
    /// Number result
    Number(f64),
    /// Boolean result
    Boolean(bool),
}

impl XPathResult {
    /// Convert result to string representation
    pub fn to_string_repr(&self) -> String {
        match self {
            XPathResult::NodeSet(nodes) => nodes.join("\n"),
            XPathResult::String(s) => s.clone(),
            XPathResult::Number(n) => n.to_string(),
            XPathResult::Boolean(b) => b.to_string(),
        }
    }

    /// Check if result is empty
    pub fn is_empty(&self) -> bool {
        match self {
            XPathResult::NodeSet(nodes) => nodes.is_empty(),
            XPathResult::String(s) => s.is_empty(),
            _ => false,
        }
    }
}
