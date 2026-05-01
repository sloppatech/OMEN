## document_codebase_summary_extracts_rust_dependencies

**Syntax:**
```rs
fn document_codebase_summary_extracts_rust_dependencies();
```

**Description:**
A unit test function that verifies the `extract_rust_use_dependencies` utility correctly parses Rust import statements. It asserts that the function returns the correct top-level module paths for a given set of use declarations.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage within the test suite
fn document_codebase_summary_extracts_rust_dependencies() {
    let deps = super::super::extract_rust_use_dependencies(
        r#"use crate::app_core::bus::EventBus;
           use std::collections::{BTreeMap, BTreeSet};
           pub use tokio::sync::Semaphore;"#,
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
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [document_codebase_user_msg_includes_ast_when_requested](document_codebase_user_msg_includes_ast_when_requested.md)
- [document_codebase_summary_extract_prefers_description_section](document_codebase_summary_extract_prefers_description_section.md)
- [document_codebase_renders_module_components_with_relative_links](document_codebase_renders_module_components_with_relative_links.md)
<!-- OMEN:SEE_ALSO:END -->
