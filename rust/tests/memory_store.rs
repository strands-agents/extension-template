use std::sync::Arc;

use strands::memory::{MemoryManager, MemoryManagerConfig, MemoryStore};
use strands_template::{TemplateMemoryStore, TemplateMemoryStoreConfig};

#[test]
fn stores_config_passed_to_the_constructor() {
    let store = TemplateMemoryStore::new(TemplateMemoryStoreConfig {
        description: Some("scratch notes".into()),
        ..TemplateMemoryStoreConfig::new("notes")
    });
    assert_eq!(store.name(), "notes");
    assert_eq!(store.description(), Some("scratch notes"));
}

#[test]
fn reads_writable_from_config_defaulting_to_false() {
    assert!(!TemplateMemoryStore::new(TemplateMemoryStoreConfig::new("notes")).writable());
    let writable = TemplateMemoryStoreConfig {
        writable: true,
        ..TemplateMemoryStoreConfig::new("notes")
    };
    assert!(TemplateMemoryStore::new(writable).writable());
}

#[test]
fn backs_the_sdk_memory_manager() {
    let store = TemplateMemoryStore::new(TemplateMemoryStoreConfig {
        writable: true,
        ..TemplateMemoryStoreConfig::new("notes")
    });
    MemoryManager::new(MemoryManagerConfig {
        stores: vec![Arc::new(store)],
        ..Default::default()
    })
    .unwrap();
}
