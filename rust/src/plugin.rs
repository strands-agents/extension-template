//! Plugin implementation.
//!
//! Plugins bundle hooks and tools into a single composable package. Implement
//! [`Plugin::init_agent`] to register hooks and (optionally) [`Plugin::get_tools`] to contribute
//! tools.
//!
//! ```no_run
//! use strands::Agent;
//! use strands_template::TemplatePlugin;
//!
//! # fn main() -> strands::Result<()> {
//! let agent = Agent::builder().plugins([TemplatePlugin]).build()?;
//! # Ok(())
//! # }
//! ```

use strands::agent::LocalAgent;
use strands::hooks::BeforeToolCallEvent;
use strands::plugins::Plugin;
use strands::tools::ToolSource;
use strands::{ToolError, async_trait, tool};

/// Brief description of what your plugin tool does.
#[tool]
async fn template_plugin_tool(
    /// Description of parameter 1.
    param1: String,
) -> Result<String, ToolError> {
    // TODO: Implement your tool logic.
    let _ = param1;
    Err(ToolError::msg("not implemented"))
}

/// A plugin that registers hooks and contributes tools.
#[derive(Debug, Default)]
pub struct TemplatePlugin;

#[async_trait]
impl Plugin for TemplatePlugin {
    fn name(&self) -> &str {
        "template-plugin"
    }

    async fn init_agent(&self, agent: &mut LocalAgent) -> strands::Result<()> {
        agent.add_hook(|_event: &mut BeforeToolCallEvent| {
            // TODO: Implement your hook logic.
        });
        Ok(())
    }

    fn get_tools(&self) -> Vec<ToolSource> {
        vec![TemplatePluginTool.into()]
    }
}
