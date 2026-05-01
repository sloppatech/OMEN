use crate::agent::tools::{build_see_also_block, upsert_see_also_block};

#[test]
fn see_also_block_is_marker_delimited() {
    let a = std::path::PathBuf::from("./Foo_Line_1.md");
    let b = std::path::PathBuf::from("../bar/Bar_Line_2.md");
    let entries = vec![("Foo", a.as_path()), ("Bar", b.as_path())];
    let block = build_see_also_block(&entries, 8);
    assert!(block.contains("<!-- OMEN:SEE_ALSO:BEGIN -->"));
    assert!(block.contains("<!-- OMEN:SEE_ALSO:END -->"));
    assert!(block.contains("[Foo]("));
    assert!(block.contains("[Bar]("));
}

#[test]
fn see_also_upsert_replaces_existing_block() {
    let base = "## Thing\n\n**Syntax:**\n```rs\nfn x() {}\n```\n\n<!-- OMEN:SEE_ALSO:BEGIN -->\nold\n<!-- OMEN:SEE_ALSO:END -->\n";
    let new_block =
        "<!-- OMEN:SEE_ALSO:BEGIN -->\n**See also:**\n- [Y](./Y.md)\n<!-- OMEN:SEE_ALSO:END -->\n";
    let out = upsert_see_also_block(base, Some(new_block));
    assert!(out.contains("- [Y](./Y.md)"));
    assert!(!out.contains("old"));
}
