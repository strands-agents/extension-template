use strands::Agent;
use strands::conversation_manager::ConversationManager;
use strands::testing::MockModel;
use strands_template::TemplateConversationManager;

#[test]
fn exposes_a_stable_name() {
    assert_eq!(
        TemplateConversationManager.name(),
        "template-conversation-manager"
    );
}

#[tokio::test]
async fn initializes_on_an_agent() {
    let mut agent = Agent::builder()
        .model(MockModel::new())
        .conversation_manager(TemplateConversationManager)
        .printer(false)
        .build()
        .unwrap();
    agent.initialize().await.unwrap();
}
