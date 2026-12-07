use strands::SessionManager;
use strands_template::{TemplateStorage, TemplateStorageConfig};

#[test]
fn backs_the_sdk_session_manager() {
    SessionManager::builder()
        .session_id("test-session")
        .storage(TemplateStorage::new(TemplateStorageConfig::default()))
        .build()
        .unwrap();
}

// TODO: Add round-trip write/read tests once the storage backend is implemented.
