use strands::Tool;
use strands_template::TemplateTool;

#[test]
fn exposes_the_expected_name() {
    assert_eq!(TemplateTool.name(), "template_tool");
}

#[test]
fn documents_its_input_schema() {
    let spec = TemplateTool.tool_spec();
    assert_eq!(spec.input_schema.unwrap()["required"][0], "param1");
}

// TODO: Add behavior tests once you implement the tool.
