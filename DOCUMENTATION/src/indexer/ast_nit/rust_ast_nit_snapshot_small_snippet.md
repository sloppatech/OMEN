## rust_ast_nit_snapshot_small_snippet

**Syntax:**
```rs
fn rust_ast_nit_snapshot_small_snippet()
```

**Description:**
Validates that serializing a small Rust function AST produces a stable, expected string representation without node or character truncation.

**Example:**
```rs
let src = r#"fn add(a: i32, b: i32) -> i32 { a + b }"#;
let (out, stats) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
assert_eq!(out, expected); // Verifies stable snapshot output
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [default](default.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [AstNitStats](AstNitStats.md)
- [emit_node](emit_node.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
<!-- OMEN:SEE_ALSO:END -->
