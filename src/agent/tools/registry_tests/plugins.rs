use super::*;

#[test]
fn loads_script_tools_from_yaml_manifests() {
    let tmp = std::env::temp_dir().join(format!("omen_plugins_test_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmp).unwrap();
    let tool_yaml = r#"
name: "hello_tool"
description: "says hi"
command: "echo hi"
"#;
    std::fs::write(tmp.join("hello.yaml"), tool_yaml).unwrap();

    let reg = ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Some(tmp.clone()),
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    );

    assert!(reg.tools.iter().any(|t| t.name() == "hello_tool"));

    // Ensure schema defaulting works when schema is omitted in the YAML.
    let schemas = reg.get_schemas();
    let hello = schemas.iter().find(|s| {
        s.get("function")
            .and_then(|f| f.get("name"))
            .and_then(|n| n.as_str())
            == Some("hello_tool")
    });
    let hello = hello.expect("hello_tool schema missing");
    let params = &hello["function"]["parameters"];
    assert_eq!(params["type"], "object");

    let _ = std::fs::remove_dir_all(&tmp);
}
