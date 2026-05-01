fn unique_temp_dir(name: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("omen-{}-{}", name, nanos))
}

#[test]
fn repo_map_loads_module_summary_index_from_documentation() {
    let root = unique_temp_dir("repo-map-summary-index");
    let doc_dir = root.join("DOCUMENTATION").join("src").join("app_core");
    std::fs::create_dir_all(&doc_dir).unwrap();
    std::fs::write(
        doc_dir.join("_module_summary.md"),
        "# Module: `src/app_core`\n\n## Purpose\nSovereign runtime state and command orchestration.\n",
    )
    .unwrap();

    let summaries = super::super::load_module_summary_index(&root);
    assert_eq!(
        summaries.get("src/app_core"),
        Some(&"Sovereign runtime state and command orchestration.".to_string())
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn repo_map_annotation_inserts_module_summary_once_per_directory() {
    let root = std::path::Path::new("/repo");
    let map = "\
/repo/src/app_core/archon.rs:\n\
  struct ArchonState (line 10)\n\
/repo/src/app_core/bus.rs:\n\
  fn publish (line 20)\n\
/repo/src/agent/tools.rs:\n\
  struct ToolRegistry (line 30)\n";

    let summaries = std::collections::BTreeMap::from([
        (
            "src/app_core".to_string(),
            "Sovereign runtime state and command execution.".to_string(),
        ),
        (
            "src/agent".to_string(),
            "Agent-facing tool orchestration and session behavior.".to_string(),
        ),
    ]);

    let annotated = super::super::annotate_repo_map_text(root, map, &summaries);
    assert_eq!(
        annotated
            .matches("[module] src/app_core — Sovereign runtime state and command execution.")
            .count(),
        1
    );
    assert!(annotated
        .contains("[module] src/agent — Agent-facing tool orchestration and session behavior."));
}
