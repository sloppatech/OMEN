use ignore::WalkBuilder;

#[test]
fn app_core_does_not_depend_on_app_rs_types() {
    let root = std::path::Path::new("src/app_core");
    assert!(root.exists(), "expected {} to exist", root.display());

    // Avoid matching this test file by not including the literal needle in source.
    let needle = "crate::".to_string() + "app::";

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
        if content.contains(&needle) {
            offenders.push(path.to_string_lossy().to_string());
        }
    }

    if !offenders.is_empty() {
        panic!(
            "Layer purity violated: src/app_core depends on {}* in:\n{}",
            needle,
            offenders.join("\n")
        );
    }
}
