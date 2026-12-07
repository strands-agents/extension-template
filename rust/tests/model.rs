use strands::models::{self, Model};
use strands_template::{TemplateModel, TemplateModelConfig};

fn model(api_key: &str, model_id: &str) -> TemplateModel {
    TemplateModel::new(TemplateModelConfig {
        api_key: api_key.into(),
        base: models::BaseModelConfig::builder()
            .model_id(model_id)
            .build(),
    })
}

#[test]
fn stores_config_passed_to_the_constructor() {
    let model = model("test-key", "test-model");
    assert_eq!(model.api_key(), "test-key");
    assert_eq!(model.model_id().as_deref(), Some("test-model"));
}

#[test]
fn merges_updates_via_update_config() {
    let model = model("k1", "m1");
    model
        .update_config(models::BaseModelConfig::builder().model_id("m2").build())
        .unwrap();
    assert_eq!(model.model_id().as_deref(), Some("m2"));
    assert_eq!(model.api_key(), "k1");
}

#[test]
fn redacts_the_api_key_in_debug_output() {
    let model = model("secret-key", "test-model");
    assert!(!format!("{model:?}").contains("secret-key"));
}

#[test]
fn redacts_the_api_key_in_config_debug_output() {
    let config = TemplateModelConfig {
        api_key: "secret-key".into(),
        ..Default::default()
    };
    assert!(!format!("{config:?}").contains("secret-key"));
}
