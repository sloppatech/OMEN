## rust_ast_nit_contains_identifier_lexemes

**Syntax:**
```rs
fn rust_ast_nit_contains_identifier_lexemes() -> ()
```

**Description:**
Verifies that the `serialize_rust_ast_nit` function correctly identifies and includes identifier lexemes in its output string representation of Rust source code.

**Parameters:**
None

**Returns:**
This is a void test procedure; it returns no value but panics if assertions fail.

**Example:**
```rs
fn rust_ast_nit_contains_identifier_lexemes() {
    let src = r#"fn hello_world() { let x = 1; }"#;
    let (out, _stats) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
    assert!(out.contains("identifier \"hello_world\""));
    assert!(out.contains("identifier \"x\""));
}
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
