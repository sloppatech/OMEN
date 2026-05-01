use crate::agent::tools::{AstNitSerializeTool, Tool};
use crate::config::{Config, SecurityConfig};

fn permissive_security() -> SecurityConfig {
    let mut sec = Config::default().security;
    sec.restrict_to_cwd = false;
    sec
}

#[tokio::test]
async fn ast_nit_serialize_can_scope_to_symbol() {
    let tmp = std::env::temp_dir().join(format!(
        "omen_ast_nit_test_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));
    std::fs::create_dir_all(&tmp).unwrap();
    let f = tmp.join("lib.rs");
    std::fs::write(
        &f,
        r#"
fn add(a: i32, b: i32) -> i32 { a + b }
fn sub(a: i32, b: i32) -> i32 { a - b }
"#,
    )
    .unwrap();

    let tool = AstNitSerializeTool;
    let security = permissive_security();
    let config = Config::default();

    let args = serde_json::json!({
        "path": f.to_string_lossy(),
        "symbol": "add"
    });
    let out = tool.execute(args, &security, &config).await.unwrap();
    assert!(out.contains("scope: symbol=add"));
    assert!(out.contains("identifier \"add\""));
}
