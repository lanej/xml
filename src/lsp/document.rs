//! Document state management for LSP server.

use dashmap::DashMap;
use tower_lsp::lsp_types::Url;
use std::sync::Arc;

/// Represents the state of an open XML document.
#[derive(Debug, Clone)]
pub struct Document {
    /// Document URI
    pub uri: Url,

    /// Document content
    pub content: String,

    /// Document version (incremented on each change)
    pub version: i32,
}

impl Document {
    /// Create a new document.
    pub fn new(uri: Url, content: String, version: i32) -> Self {
        Self {
            uri,
            content,
            version,
        }
    }

    /// Update document content.
    pub fn update(&mut self, content: String, version: i32) {
        self.content = content;
        self.version = version;
    }
}

/// Manager for tracking open documents.
///
/// Uses DashMap for concurrent access to documents across async tasks.
#[derive(Debug, Clone)]
pub struct DocumentManager {
    documents: Arc<DashMap<String, Document>>,
}

impl DocumentManager {
    /// Create a new document manager.
    pub fn new() -> Self {
        Self {
            documents: Arc::new(DashMap::new()),
        }
    }

    /// Add or update a document.
    pub fn insert(&self, uri: Url, content: String, version: i32) {
        let doc = Document::new(uri.clone(), content, version);
        self.documents.insert(uri.to_string(), doc);
    }

    /// Get a document by URI.
    pub fn get(&self, uri: &Url) -> Option<Document> {
        self.documents.get(&uri.to_string()).map(|doc| doc.clone())
    }

    /// Remove a document by URI.
    pub fn remove(&self, uri: &Url) -> Option<Document> {
        self.documents.remove(&uri.to_string()).map(|(_, doc)| doc)
    }

    /// Update an existing document.
    pub fn update(&self, uri: &Url, content: String, version: i32) -> Option<()> {
        self.documents.get_mut(&uri.to_string()).map(|mut doc| {
            doc.update(content, version);
        })
    }

    /// Check if a document exists.
    pub fn contains(&self, uri: &Url) -> bool {
        self.documents.contains_key(&uri.to_string())
    }
}

impl Default for DocumentManager {
    fn default() -> Self {
        Self::new()
    }
}
