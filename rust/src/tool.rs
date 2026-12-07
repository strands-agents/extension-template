//! Tool implementation.
//!
//! Tools let agents interact with external systems and perform actions. The `#[tool]` macro
//! turns an async function into a tool: its doc comment is the description, its arguments
//! (with their doc comments) are the input schema, and it generates a unit struct named after
//! the function in PascalCase.
//!
//! ```no_run
//! use strands::Agent;
//! use strands_template::TemplateTool;
//!
//! # fn main() -> strands::Result<()> {
//! let agent = Agent::builder().tools([TemplateTool]).build()?;
//! # Ok(())
//! # }
//! ```

use strands::{ToolError, tool};

/// Brief description of what your tool does.
#[tool]
pub async fn template_tool(
    /// Description of parameter 1.
    param1: String,
) -> Result<String, ToolError> {
    // TODO: Implement your tool logic.
    let _ = param1;
    Err(ToolError::msg("not implemented"))
}
