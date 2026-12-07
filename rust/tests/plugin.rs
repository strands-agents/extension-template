use strands::Agent;
use strands::plugins::Plugin;
use strands::testing::MockModel;
use strands_template::TemplatePlugin;

#[test]
fn exposes_a_stable_name() {
    assert_eq!(TemplatePlugin.name(), "template-plugin");
}

#[test]
fn contributes_tools_via_get_tools() {
    assert_eq!(TemplatePlugin.get_tools().len(), 1);
}

#[tokio::test]
async fn registers_its_tool_on_the_agent() {
    let mut agent = Agent::builder()
        .model(MockModel::new())
        .plugins([TemplatePlugin])
        .printer(false)
        .build()
        .unwrap();
    agent.initialize().await.unwrap();
    assert!(
        agent
            .tools()
            .iter()
            .any(|tool| tool.name() == "template_plugin_tool")
    );
}
