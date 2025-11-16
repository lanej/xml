//! Text document synchronization handlers.
//!
//! Handles notifications for document lifecycle:
//! - didOpen: Document opened in editor
//! - didChange: Document content changed
//! - didSave: Document saved to disk
//! - didClose: Document closed in editor

use tower_lsp::lsp_types::*;
use tower_lsp::Client;

use crate::lsp::config::LspConfig;
use crate::lsp::document::DocumentManager;
use crate::lsp::handlers::{diagnostics, formatting};

/// Handle textDocument/didOpen notification.
///
/// Stores the document in the document manager and triggers initial parsing/validation.
pub async fn handle_did_open(
    documents: &DocumentManager,
    client: &Client,
    params: DidOpenTextDocumentParams,
) {
    let uri = params.text_document.uri;
    let content = params.text_document.text;
    let version = params.text_document.version;

    documents.insert(uri.clone(), content, version);

    // Validate and publish diagnostics
    if let Some(doc) = documents.get(&uri) {
        let diags = diagnostics::validate_xml(&doc);
        diagnostics::publish_diagnostics(client, uri.clone(), diags).await;
    }

    log::info!("Document opened: {}", uri);
}

/// Handle textDocument/didChange notification.
///
/// Updates document content and triggers debounced parsing/validation.
pub async fn handle_did_change(
    documents: &DocumentManager,
    client: &Client,
    params: DidChangeTextDocumentParams,
) {
    let uri = params.text_document.uri;
    let version = params.text_document.version;

    // We use full text document sync, so we expect exactly one change with the full content
    if let Some(change) = params.content_changes.first() {
        documents.update(&uri, change.text.clone(), version);

        // Validate and publish diagnostics
        if let Some(doc) = documents.get(&uri) {
            let diags = diagnostics::validate_xml(&doc);
            diagnostics::publish_diagnostics(client, uri.clone(), diags).await;
        }

        log::debug!("Document updated: {} (version {})", uri, version);
    }
}

/// Handle textDocument/didSave notification.
///
/// Triggers revalidation of the document and optionally formats it.
pub async fn handle_did_save(
    documents: &DocumentManager,
    client: &Client,
    params: DidSaveTextDocumentParams,
    config: &LspConfig,
) {
    let uri = params.text_document.uri;

    // Format on save if enabled
    if config.format.enabled && config.format.format_on_save {
        if let Some(doc) = documents.get(&uri) {
            if let Some(edits) = formatting::format_document(&doc, config) {
                let edit = WorkspaceEdit {
                    changes: Some(vec![(uri.clone(), edits)].into_iter().collect()),
                    document_changes: None,
                    change_annotations: None,
                };

                // Apply the formatting edit
                let apply_result = client.apply_edit(edit).await;
                match apply_result {
                    Ok(result) => {
                        if result.applied {
                            log::info!("Document formatted on save: {}", uri);
                        } else {
                            log::warn!("Failed to apply format on save: {}", uri);
                        }
                    }
                    Err(e) => {
                        log::error!("Error applying format on save: {}", e);
                    }
                }

                // Update the document content after formatting
                // Note: The editor will send us a didChange notification with the new content
            }
        }
    }

    // Revalidate on save
    if let Some(doc) = documents.get(&uri) {
        let diags = diagnostics::validate_xml(&doc);
        diagnostics::publish_diagnostics(client, uri.clone(), diags).await;
    }

    log::info!("Document saved: {}", uri);
}

/// Handle textDocument/didClose notification.
///
/// Removes document from manager and cleans up resources.
pub async fn handle_did_close(
    documents: &DocumentManager,
    params: DidCloseTextDocumentParams,
) {
    let uri = params.text_document.uri;
    documents.remove(&uri);
    log::info!("Document closed: {}", uri);
}

#[cfg(test)]
mod tests {
    use super::*;
    use tower_lsp::lsp_types::InitializeParams;

    // Helper to create a mock client for tests
    async fn mock_client() -> Client {
        let (service, _socket) = tower_lsp::LspService::new(|client| {
            crate::lsp::server::XmlLspServer::new(client)
        });
        // Extract client from service (for testing only)
        // In real tests, we'd use the actual LSP client
        // For now, we'll skip client-dependent tests
        unimplemented!("Mock client not needed for basic document lifecycle test")
    }

    #[tokio::test]
    async fn test_document_lifecycle_no_validation() {
        // Test without validation (no client needed)
        let documents = DocumentManager::new();
        let uri: Url = "file:///test.xml".parse().unwrap();

        // Manual document operations
        documents.insert(uri.clone(), "<root>content</root>".to_string(), 1);
        assert!(documents.contains(&uri));
        assert_eq!(documents.get(&uri).unwrap().version, 1);

        documents.update(&uri, "<root>updated</root>".to_string(), 2);
        assert_eq!(documents.get(&uri).unwrap().version, 2);
        assert_eq!(documents.get(&uri).unwrap().content, "<root>updated</root>");

        documents.remove(&uri);
        assert!(!documents.contains(&uri));
    }
}
