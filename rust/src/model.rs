//! Model provider implementation.
//!
//! Model providers connect agents to LLM APIs by implementing the [`Model`] trait. Implement
//! [`Model::stream`] to translate between Strands stream events and your provider's wire
//! protocol.
//!
//! ```no_run
//! use strands::Agent;
//! use strands::models;
//! use strands_template::{TemplateModel, TemplateModelConfig};
//!
//! # fn main() -> strands::Result<()> {
//! let model = TemplateModel::new(TemplateModelConfig {
//!     api_key: std::env::var("API_KEY").unwrap_or_default(),
//!     base: models::BaseModelConfig::builder().model_id("my-model").build(),
//! });
//! let agent = Agent::builder().model(model).build()?;
//! # Ok(())
//! # }
//! ```

use std::fmt;
use std::sync::{PoisonError, RwLock};

use strands::models::streaming::ModelStreamEvent;
use strands::models::{self, BoxStream, Model, ModelRequest};
use strands::{Error, Result};

/// Configuration for [`TemplateModel`].
#[derive(Clone, Default)]
pub struct TemplateModelConfig {
    /// API key for the upstream provider.
    pub api_key: String,
    /// Model id, token limits and sampling settings shared by every provider.
    pub base: models::BaseModelConfig,
}

impl fmt::Debug for TemplateModelConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TemplateModelConfig")
            .field("api_key", &"<redacted>")
            .field("base", &self.base)
            .finish()
    }
}

/// A model provider for your LLM API.
pub struct TemplateModel {
    api_key: String,
    config: RwLock<models::BaseModelConfig>,
}

impl TemplateModel {
    /// Creates the provider from its configuration.
    pub fn new(config: TemplateModelConfig) -> Self {
        Self {
            api_key: config.api_key,
            config: RwLock::new(config.base),
        }
    }

    /// The API key the provider authenticates with.
    pub fn api_key(&self) -> &str {
        &self.api_key
    }
}

impl fmt::Debug for TemplateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TemplateModel")
            .field("api_key", &"<redacted>")
            .field("config", &self.config)
            .finish()
    }
}

impl Model for TemplateModel {
    fn stream(&self, _request: ModelRequest) -> BoxStream<'static, Result<ModelStreamEvent>> {
        // TODO: Implement streaming.
        //
        // Yield ModelMessageStartEvent, then one or more ModelContentBlockStartEvent /
        // ModelContentBlockDeltaEvent / ModelContentBlockStopEvent triples, then
        // ModelMessageStopEvent and an optional ModelMetadataEvent. The stream is 'static, so
        // clone what it needs (a config snapshot, a client handle) out of `self`.
        //
        // See the `Model` trait docs and the SDK's BedrockModel for a worked example.
        Box::pin(futures::stream::iter([Err(Error::other(
            "not implemented",
        ))]))
    }

    fn get_config(&self) -> models::BaseModelConfig {
        self.config
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn update_config(&self, config: models::BaseModelConfig) -> Result<()> {
        self.config
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .merge(config);
        Ok(())
    }
}
