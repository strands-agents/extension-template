//! Intervention handler implementation.
//!
//! Intervention handlers are composable control layers for agents. Override lifecycle methods
//! to intercept events and return typed decisions (proceed, deny, guide, confirm, transform).
//!
//! ```no_run
//! use strands::Agent;
//! use strands_template::TemplateIntervention;
//!
//! # fn main() -> strands::Result<()> {
//! let agent = Agent::builder().interventions([TemplateIntervention]).build()?;
//! # Ok(())
//! # }
//! ```

use strands::async_trait;
use strands::hooks::BeforeToolCallEvent;
use strands::interventions::{InterventionAction, InterventionHandler, InterventionResult};

/// An intervention handler that gates the agent's lifecycle.
#[derive(Debug, Default)]
pub struct TemplateIntervention;

#[async_trait]
impl InterventionHandler for TemplateIntervention {
    fn name(&self) -> &str {
        "template-intervention"
    }

    // Override any lifecycle methods you need, not just before_tool_call.

    async fn before_tool_call(
        &self,
        _event: &mut BeforeToolCallEvent,
    ) -> InterventionResult<BeforeToolCallEvent> {
        // TODO: Implement your intervention logic.
        Ok(InterventionAction::proceed())
    }
}
