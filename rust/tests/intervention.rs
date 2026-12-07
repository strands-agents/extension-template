use strands::Agent;
use strands::interventions::InterventionHandler;
use strands::testing::MockModel;
use strands_template::TemplateIntervention;

#[test]
fn exposes_a_stable_name() {
    assert_eq!(TemplateIntervention.name(), "template-intervention");
}

#[tokio::test]
async fn lets_the_agent_run() {
    let mut agent = Agent::builder()
        .model(MockModel::new().with_turn("Hello!"))
        .interventions([TemplateIntervention])
        .printer(false)
        .build()
        .unwrap();
    assert_eq!(agent.invoke("Hi").await.unwrap().to_string(), "Hello!");
}
