use ignore::WalkBuilder;

#[test]
fn app_core_ui_imports_are_restricted() {
    // Phase 5 layering rule (per current repo decisions):
    // - `app_core` must not depend on UI shell types defined in the `app` module (covered by layer_purity).
    // - `app_core` may depend on a *very small* subset of the ui module types that are treated as stable,
    //   surgical UI-facing structs (currently Artifact + ToolLogEntry).
    //
    // This test prevents accidental growth of `app_core -> ui` coupling.

    let root = std::path::Path::new("src/app_core");
    assert!(root.exists(), "expected {} to exist", root.display());

    let ui_prefix = "crate::".to_string() + "ui::";
    let allowed: Vec<String> = vec![
        ui_prefix.clone() + "artifact::",
        ui_prefix.clone() + "tool_log::",
        ui_prefix.clone() + "theme::",
    ];

    let mut offenders: Vec<String> = Vec::new();
    for entry in WalkBuilder::new(root).standard_filters(true).build() {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(path) else {
            continue;
        };
        if content.contains(&ui_prefix) && !allowed.iter().any(|a| content.contains(a)) {
            offenders.push(path.to_string_lossy().to_string());
        }
    }

    if !offenders.is_empty() {
        panic!(
            "Cross-layer coupling violated: app_core imports ui outside allowlist.\nAllowlist: {}\nOffenders:\n{}",
            allowed.join(", "),
            offenders.join("\n")
        );
    }
}
