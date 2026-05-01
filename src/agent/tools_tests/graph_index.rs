use crate::agent::tools::{GraphIndexTool, Tool};
use crate::config::{Config, SecurityConfig, StorageBackend};
use crate::graphstore::GraphStore;

fn permissive_security() -> SecurityConfig {
    let mut sec = Config::default().security;
    sec.restrict_to_cwd = false;
    sec
}

#[tokio::test]
async fn graph_index_indexes_rust_files_into_sqlite_graphstore() {
    let tmpdir = std::env::temp_dir().join(format!("omen_graph_src_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&tmpdir).unwrap();

    std::fs::write(
        tmpdir.join("lib.rs"),
        r#"
mod foo;
fn a() { foo::b(); }
"#,
    )
    .unwrap();
    std::fs::write(
        tmpdir.join("foo.rs"),
        r#"
pub fn b() {}
"#,
    )
    .unwrap();
    std::fs::write(
        tmpdir.join("calls.rs"),
        r#"fn a() { b(); }
fn b() {}
"#,
    )
    .unwrap();

    let db_path = std::env::temp_dir().join(format!("omen_graph_db_{}.db", uuid::Uuid::new_v4()));
    let mut cfg = Config::default();
    cfg.storage.backend = StorageBackend::Sqlite;
    cfg.storage.sqlite.path = Some(db_path.to_string_lossy().to_string());

    let tool = GraphIndexTool;
    let security = permissive_security();
    let args = serde_json::json!({
        "path": tmpdir.to_string_lossy(),
        "force": true,
        "extensions": ["rs"]
    });
    let _ = tool.execute(args, &security, &cfg).await.unwrap();

    let store = crate::graphstore::sqlite::SqliteGraphStore::new(&db_path).unwrap();
    store.init().await.unwrap();

    let syms = store.get_file_symbols("lib.rs").await.unwrap();
    assert!(syms.iter().any(|s| s.name == "a"));

    let neigh = store
        .neighbors(
            &crate::graphstore::NodeRef::File {
                path: "lib.rs".to_string(),
            },
            50,
        )
        .await
        .unwrap();
    assert!(neigh.iter().any(|(k, n)| {
        *k == crate::graphstore::EdgeKind::Mod
            && matches!(n, crate::graphstore::NodeRef::File { path } if path == "foo.rs")
    }));

    // Intra-file Call edges (identifier calls only).
    let call_neigh = store
        .neighbors(
            &crate::graphstore::NodeRef::Symbol {
                file: "calls.rs".to_string(),
                name: "a".to_string(),
                line: 1,
                kind: "fn".to_string(),
            },
            50,
        )
        .await
        .unwrap();
    assert!(call_neigh.iter().any(|(k, n)| {
        *k == crate::graphstore::EdgeKind::Call
            && matches!(n, crate::graphstore::NodeRef::Symbol { file, name, .. } if file == "calls.rs" && name == "b")
    }));
}
