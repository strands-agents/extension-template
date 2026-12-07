//! Memory store implementation.
//!
//! Memory stores give an agent cross-session knowledge: a
//! [`MemoryManager`](strands::memory::MemoryManager) searches them to recall facts and, when
//! writable, writes new ones.
//!
//! ```no_run
//! use std::sync::Arc;
//!
//! use strands::Agent;
//! use strands::memory::{MemoryManager, MemoryManagerConfig};
//! use strands_template::{TemplateMemoryStore, TemplateMemoryStoreConfig};
//!
//! # fn main() -> strands::Result<()> {
//! let store = TemplateMemoryStore::new(TemplateMemoryStoreConfig::new("notes"));
//! let manager = MemoryManager::new(MemoryManagerConfig {
//!     stores: vec![Arc::new(store)],
//!     ..Default::default()
//! })?;
//! let agent = Agent::builder().memory_manager(manager).build()?;
//! # Ok(())
//! # }
//! ```

use strands::memory::{
    AddMessagesContext, ExtractionConfig, MemoryEntry, MemoryStore, SearchOptions,
};
use strands::{Error, JsonObject, JsonValue, Message, Result, async_trait};

/// Configuration for [`TemplateMemoryStore`].
#[derive(Debug, Clone, Default)]
pub struct TemplateMemoryStoreConfig {
    /// The store name, unique among the manager's stores.
    pub name: String,
    /// What the store holds, shown to the model in the memory tools.
    pub description: Option<String>,
    /// Maximum number of results a search returns.
    pub max_search_results: Option<usize>,
    /// Whether the store accepts writes. Defaults to `false`.
    pub writable: bool,
    /// How the manager extracts memories from the conversation into this store.
    pub extraction: Option<ExtractionConfig>,
    // TODO: Add the backend-specific fields your store needs (e.g. namespace, index name).
}

impl TemplateMemoryStoreConfig {
    /// A read-only store configuration with the given name.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }
}

/// A memory store backed by your search service.
#[derive(Debug)]
pub struct TemplateMemoryStore {
    config: TemplateMemoryStoreConfig,
}

impl TemplateMemoryStore {
    /// Creates the store from its configuration.
    pub fn new(config: TemplateMemoryStoreConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl MemoryStore for TemplateMemoryStore {
    fn name(&self) -> &str {
        &self.config.name
    }

    fn description(&self) -> Option<&str> {
        self.config.description.as_deref()
    }

    fn max_search_results(&self) -> Option<usize> {
        self.config.max_search_results
    }

    fn writable(&self) -> bool {
        self.config.writable
    }

    fn extraction(&self) -> Option<ExtractionConfig> {
        self.config.extraction.clone()
    }

    async fn search(&self, _query: &str, _options: SearchOptions) -> Result<Vec<MemoryEntry>> {
        // TODO: Query your backend and map each hit to a MemoryEntry, ordered by relevance.
        Err(Error::other("not implemented"))
    }

    // Implement add, add_messages or both, and keep the matching implements_* flag in sync:
    // the manager reads the flags to route writes.

    fn implements_add(&self) -> bool {
        true
    }

    async fn add(&self, _content: &str, _metadata: Option<JsonObject>) -> Result<JsonValue> {
        // Write one discrete entry (e.g. into a vector DB).
        Err(Error::other("not implemented"))
    }

    fn implements_add_messages(&self) -> bool {
        true
    }

    async fn add_messages(
        &self,
        _messages: &[Message],
        _context: AddMessagesContext,
    ) -> Result<JsonValue> {
        // Ingest raw conversation turns for server-side extraction. Drop this method (and its
        // flag) for vector-DB-style backends.
        Err(Error::other("not implemented"))
    }
}
