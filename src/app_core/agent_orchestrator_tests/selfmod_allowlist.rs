use super::*;

#[test]
fn selfmod_gating_removes_create_plan_for_edit_patch_turns() {
    let mut cfg = Config::default();
    cfg.selfmod.enabled = true;
    let security = cfg.security.clone();

    let mut allow: std::collections::HashSet<String> = [
        "create_plan",
        "write_file",
        "append_file",
        "search_replace",
        "read_file",
    ]
    .into_iter()
    .map(|s| s.to_string())
    .collect();

    apply_selfmod_gating_to_allowlist(&mut allow, &cfg, &security, &RouterIntent::EditPatch);

    assert!(!allow.contains("create_plan"));
    assert!(!allow.contains("write_file"));
    assert!(!allow.contains("append_file"));
    assert!(!allow.contains("search_replace"));
    assert!(allow.contains("selfmod_plan"));
    assert!(allow.contains("selfmod_apply"));
    assert!(allow.contains("read_file"));
}
