//! Conversation manager implementation.
//!
//! Conversation managers control how the agent's messages are reduced when the context window
//! is at risk of overflowing. Implement [`ConversationManager::reduce`] to edit
//! `options.agent.messages_mut()` in place and return `true` if anything was removed.
//!
//! ```no_run
//! use strands::Agent;
//! use strands_template::TemplateConversationManager;
//!
//! # fn main() -> strands::Result<()> {
//! let agent = Agent::builder().conversation_manager(TemplateConversationManager).build()?;
//! # Ok(())
//! # }
//! ```

use strands::async_trait;
use strands::conversation_manager::{ConversationManager, ConversationManagerReduceOptions};

/// A strategy for keeping the conversation within the context window.
#[derive(Debug, Default)]
pub struct TemplateConversationManager;

#[async_trait]
impl ConversationManager for TemplateConversationManager {
    fn name(&self) -> &str {
        "template-conversation-manager"
    }

    async fn reduce(
        &self,
        _options: ConversationManagerReduceOptions<'_>,
    ) -> strands::Result<bool> {
        // TODO: Edit `_options.agent.messages_mut()` in place and return whether anything was
        // removed. When `_options.error` is set this is overflow recovery and MUST free enough
        // room for the next model call to succeed.
        Ok(false)
    }
}
