## rust_test_tags

**Syntax:**
```rs
fn rust_test_tags(content: &str) -> Vec<crate::indexer::Tag>
```

**Description:**
Extracts test function identifiers from Rust source code by identifying `#[test]` attributes and their associated function signatures. It returns a list of tags containing the function name, kind, and line number for each detected test case.

**Parameters:**
- `content` — The raw source code string to scan for test markers and declarations.

**Returns:**
A vector of `Tag` objects where each entry represents an identified test function with its metadata (name, kind="test", line number).

**Example:**
```rs
// Input:
let src = r#"
#[test]
fn my_example_test() {
    assert_eq!(1, 1);
}
"#;

// Result contains a Tag with name="my_example_test" and kind="test"
rust_test_tags(src); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [GraphIndexTool](GraphIndexTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
