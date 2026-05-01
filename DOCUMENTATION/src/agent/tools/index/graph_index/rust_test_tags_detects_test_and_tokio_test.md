## rust_test_tags_detects_test_and_tokio_test

**Syntax:**
```rs
fn rust_test_tags_detects_test_and_tokio_test()
```

**Description:**
This function verifies that the `rust_test_tags` utility correctly identifies test cases annotated with both standard `#[test]` and asynchronous `#[tokio::test]` attributes. It also confirms detection of tests combining `#[should_panic]` with `#[test]`.

**Example:**
```rs
// Minimal usage example demonstrating the assertion logic:
let src = r#"
    #[test] fn unit_a() {}
    #[tokio::test] async fn unit_b() {}
    #[should_panic] #[test] fn unit_c() {}
"#;
let tags = rust_test_tags(src);
let names: BTreeSet<String> = tags.into_iter().map(|t| t.name).collect();

assert!(names.contains("unit_a")); // Detected standard test
assert!(names.contains("unit_b")); // Detected tokio test
assert!(names.contains("unit_c")); // Detected panic test
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [rust_test_tags](rust_test_tags.md)
- [GraphIndexTool](GraphIndexTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
<!-- OMEN:SEE_ALSO:END -->
