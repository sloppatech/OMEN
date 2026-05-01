use crate::agent::tools::CodeRepresentation;

#[test]
fn document_codebase_user_msg_includes_ast_when_requested() {
    let msg = super::super::build_document_user_msg(
        CodeRepresentation::Hybrid,
        "fn",
        "add",
        "src/lib.rs",
        1,
        1,
        "rs",
        "fn add(a: i32, b: i32) -> i32 { a + b }",
        Some((
            "(source_file (function_item (identifier \"add\")))".to_string(),
            crate::indexer::AstNitStats {
                nodes_emitted: 1,
                truncated_by_nodes: false,
                truncated_by_chars: false,
            },
        )),
    );
    assert!(msg.contains("```rs"));
    assert!(msg.contains("```ast-nit"));
}

#[test]
fn document_codebase_summary_extract_prefers_description_section() {
    let doc = r#"
## GraphStore

**Syntax:**
```rs
pub struct GraphStore;
```

**Description:**
Primary graph handle for file, symbol, and edge persistence.

**Example:**
```rs
let store = GraphStore;
```
"#;

    let summary = super::super::extract_symbol_doc_summary(doc);
    assert_eq!(
        summary,
        "Primary graph handle for file, symbol, and edge persistence."
    );
}

#[test]
fn document_codebase_summary_extracts_rust_dependencies() {
    let deps = super::super::extract_rust_use_dependencies(
        r#"
use crate::app_core::bus::EventBus;
use std::collections::{BTreeMap, BTreeSet};
pub use tokio::sync::Semaphore;
"#,
    );

    let deps: Vec<_> = deps.into_iter().collect();
    assert_eq!(
        deps,
        vec![
            "crate::app_core".to_string(),
            "std::collections".to_string(),
            "tokio::sync".to_string()
        ]
    );
}

#[test]
fn document_codebase_renders_module_components_with_relative_links() {
    let plan = super::super::ModuleSummaryPlan {
        module_path: "src/app_core".to_string(),
        summary_dir: std::path::PathBuf::from("DOCUMENTATION/src/app_core"),
        summary_path: std::path::PathBuf::from("DOCUMENTATION/src/app_core/_module_summary.md"),
        state_path: std::path::PathBuf::from(
            "DOCUMENTATION/src/app_core/_module_summary.state.json",
        ),
        source_files: vec!["src/app_core/mod.rs".to_string()],
        dependencies: vec!["crate::agent".to_string()],
        symbols: vec![super::super::ModuleSymbolDoc {
            name: "GraphStore".to_string(),
            kind: "struct".to_string(),
            summary: "Primary graph handle.".to_string(),
            doc_path: std::path::PathBuf::from("DOCUMENTATION/src/app_core/mod/GraphStore.md"),
        }],
        input_hashes: std::collections::BTreeMap::new(),
    };

    let table = super::super::render_module_components_table(&plan);
    assert!(table.contains("[`GraphStore`](mod/GraphStore.md)"));
    assert!(table.contains("Primary graph handle."));
}
