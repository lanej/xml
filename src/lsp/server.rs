//! Main LSP server implementation using tower-lsp.

use dashmap::DashMap;
use std::sync::Arc;
use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer};

use crate::lsp::config::LspConfig;
use crate::lsp::document::DocumentManager;
use crate::schema::SchemaRegistry;

/// XML LSP server implementation.
///
/// This server provides LSP features for XML editing including:
/// - Real-time validation
/// - Document formatting
/// - Code completion (schema-aware)
/// - Hover information (schema-aware)
/// - Document symbols
/// - Folding ranges
#[derive(Debug)]
pub struct XmlLspServer {
    /// LSP client for communicating with the editor
    client: Client,

    /// Document manager for tracking open files
    documents: DocumentManager,

    /// Server configuration
    config: DashMap<String, LspConfig>,

    /// Schema registry for XSD schema caching
    schema_registry: Arc<SchemaRegistry>,
}

impl XmlLspServer {
    /// Create a new XML LSP server.
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: DocumentManager::new(),
            config: DashMap::new(),
            schema_registry: Arc::new(SchemaRegistry::new()),
        }
    }

    /// Get a reference to the schema registry.
    pub fn schema_registry(&self) -> &Arc<SchemaRegistry> {
        &self.schema_registry
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for XmlLspServer {
    async fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        // Store workspace configuration if provided
        let workspace_uri = if let Some(folders) = params.workspace_folders {
            folders.first().map(|f| f.uri.to_string())
        } else {
            params.root_uri.map(|uri| uri.to_string())
        };

        if let Some(uri) = workspace_uri {
            let config = LspConfig::default();
            self.config.insert(uri, config);
        }

        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                document_formatting_provider: Some(OneOf::Left(true)),
                document_symbol_provider: Some(OneOf::Left(true)),
                folding_range_provider: Some(FoldingRangeProviderCapability::Simple(true)),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![
                        "<".to_string(),
                        "/".to_string(),
                        " ".to_string(),
                    ]),
                    ..Default::default()
                }),
                workspace: Some(WorkspaceServerCapabilities {
                    workspace_folders: Some(WorkspaceFoldersServerCapabilities {
                        supported: Some(true),
                        change_notifications: Some(OneOf::Left(true)),
                    }),
                    file_operations: None,
                }),
                ..Default::default()
            },
            server_info: Some(ServerInfo {
                name: "xml-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _params: InitializedParams) {
        self.client
            .log_message(MessageType::INFO, "XML LSP server initialized")
            .await;

        // Register file watchers for .xsd schema files
        let registration = Registration {
            id: "watch-xsd-files".to_string(),
            method: "workspace/didChangeWatchedFiles".to_string(),
            register_options: Some(
                serde_json::to_value(DidChangeWatchedFilesRegistrationOptions {
                    watchers: vec![FileSystemWatcher {
                        glob_pattern: GlobPattern::String("**/*.xsd".to_string()),
                        kind: Some(WatchKind::all()),
                    }],
                })
                .unwrap(),
            ),
        };

        if let Err(e) = self.client.register_capability(vec![registration]).await {
            log::warn!("Failed to register file watchers: {}", e);
        }
    }

    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        use crate::lsp::handlers::text_sync;
        text_sync::handle_did_open(&self.documents, &self.client, params).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        use crate::lsp::handlers::text_sync;
        text_sync::handle_did_change(&self.documents, &self.client, params).await;
    }

    async fn did_save(&self, params: DidSaveTextDocumentParams) {
        use crate::lsp::handlers::text_sync;

        // Get config (use default if not found)
        let config = self
            .config
            .iter()
            .next()
            .map(|entry| entry.value().clone())
            .unwrap_or_default();

        text_sync::handle_did_save(&self.documents, &self.client, params, &config).await;
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        use crate::lsp::handlers::text_sync;
        text_sync::handle_did_close(&self.documents, params).await;
    }

    async fn formatting(&self, params: DocumentFormattingParams) -> Result<Option<Vec<TextEdit>>> {
        use crate::lsp::handlers::formatting;

        let uri = params.text_document.uri;

        // Get document
        let doc = match self.documents.get(&uri) {
            Some(d) => d,
            None => return Ok(None),
        };

        // Get config (use default if not found)
        let config = self
            .config
            .get(&uri.to_string())
            .map(|c| c.clone())
            .unwrap_or_default();

        // Format document
        Ok(formatting::format_document(&doc, &config))
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> Result<Option<DocumentSymbolResponse>> {
        use crate::lsp::handlers::symbols;

        let uri = params.text_document.uri;

        // Get document
        let doc = match self.documents.get(&uri) {
            Some(d) => d,
            None => return Ok(None),
        };

        // Get symbols
        let symbols = symbols::get_document_symbols(&doc);
        Ok(symbols.map(DocumentSymbolResponse::Nested))
    }

    async fn folding_range(&self, params: FoldingRangeParams) -> Result<Option<Vec<FoldingRange>>> {
        use crate::lsp::handlers::symbols;

        let uri = params.text_document.uri;

        // Get document
        let doc = match self.documents.get(&uri) {
            Some(d) => d,
            None => return Ok(None),
        };

        // Get folding ranges
        Ok(symbols::get_folding_ranges(&doc))
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        use crate::lsp::handlers::hover;

        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        // Get document
        let doc = match self.documents.get(&uri) {
            Some(d) => d,
            None => return Ok(None),
        };

        // Get hover information (schema-aware)
        Ok(hover::get_hover(&doc, position, &self.schema_registry))
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        use crate::lsp::handlers::completion;

        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;

        // Get document
        let doc = match self.documents.get(&uri) {
            Some(d) => d,
            None => return Ok(None),
        };

        // Get completions (schema-aware)
        let items = completion::get_completions(&doc, position, &self.schema_registry);
        Ok(items.map(CompletionResponse::Array))
    }

    async fn did_change_configuration(&self, params: DidChangeConfigurationParams) {
        log::info!("Configuration changed: {:?}", params);

        // In a full implementation, we would:
        // 1. Parse the new settings from params.settings
        // 2. Update self.config for affected workspaces
        // 3. Revalidate/reformat affected documents

        self.client
            .log_message(MessageType::INFO, "Configuration updated")
            .await;
    }

    async fn did_change_watched_files(&self, params: DidChangeWatchedFilesParams) {
        // Handle changes to .xsd schema files
        for change in params.changes {
            let path = std::path::PathBuf::from(change.uri.path());

            // Check if this is an XSD file
            if path.extension().and_then(|ext| ext.to_str()) == Some("xsd") {
                match change.typ {
                    FileChangeType::CHANGED | FileChangeType::DELETED => {
                        // Invalidate the schema cache for this file
                        self.schema_registry.invalidate(&path);

                        log::info!("Schema file changed, cache invalidated: {:?}", path);

                        self.client
                            .log_message(
                                MessageType::INFO,
                                format!("Schema file updated: {}", path.display()),
                            )
                            .await;
                    }
                    FileChangeType::CREATED => {
                        log::info!("New schema file detected: {:?}", path);
                    }
                    _ => {}
                }
            }
        }
    }
}
