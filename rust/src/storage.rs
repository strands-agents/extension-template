//! Storage implementation.
//!
//! Storage backends persist raw bytes under string keys. The SDK uses the [`Storage`] trait for
//! session snapshots, context offloading, and anything else that needs durable key-value
//! persistence. To add a session backend, implement `Storage` and pass it to the SDK's
//! [`SessionManager`](strands::SessionManager).
//!
//! ```no_run
//! use strands::{Agent, SessionManager};
//! use strands_template::{TemplateStorage, TemplateStorageConfig};
//!
//! # fn main() -> strands::Result<()> {
//! let session_manager = SessionManager::builder()
//!     .session_id("my-session")
//!     .storage(TemplateStorage::new(TemplateStorageConfig::default()))
//!     .build()?;
//! let agent = Agent::builder().session_manager(session_manager).build()?;
//! # Ok(())
//! # }
//! ```

use strands::storage::Storage;
use strands::{Error, Result, async_trait};

/// Configuration for [`TemplateStorage`].
#[derive(Debug, Clone, Default)]
pub struct TemplateStorageConfig {
    // TODO: Add the backend-specific fields your storage needs.
}

/// A storage backend for your key-value store.
#[derive(Debug)]
pub struct TemplateStorage {
    #[allow(dead_code, reason = "read it once the backend is implemented")]
    config: TemplateStorageConfig,
}

impl TemplateStorage {
    /// Creates the storage from its configuration.
    pub fn new(config: TemplateStorageConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl Storage for TemplateStorage {
    async fn write(&self, _key: &str, _data: &[u8]) -> Result<()> {
        // TODO: Persist the data to your backend.
        Err(Error::other("not implemented"))
    }

    async fn read(&self, _key: &str) -> Result<Option<Vec<u8>>> {
        // TODO: Read from your backend; return Ok(None) when the key does not exist.
        Err(Error::other("not implemented"))
    }

    async fn delete(&self, _key: &str) -> Result<()> {
        // TODO: Delete from your backend. A no-op when the key does not exist.
        Err(Error::other("not implemented"))
    }

    async fn list(&self, _prefix: &str) -> Result<Vec<String>> {
        // TODO: Return the keys that start with the prefix, sorted ascending.
        Err(Error::other("not implemented"))
    }

    fn storage_type(&self) -> &str {
        "TemplateStorage"
    }
}
