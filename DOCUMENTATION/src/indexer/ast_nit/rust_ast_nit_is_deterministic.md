## rust_ast_nit_is_deterministic

**Syntax:**
```rs
fn rust_ast_nit_is_deterministic()
```

**Description:**
Verifies that serializing the same Rust source code twice using `serialize_rust_ast_nit` produces identical Abstract Syntax Trees and emission counts. This ensures the AST generation process is deterministic regardless of internal randomness or ordering variations.

**Parameters:**
None

**Example:**
```rs
fn test_determinism() {
    let src = r#"
        fn add(a: i32, b: i32) -> i32 { a + b }
    "#;
    let (a, sa) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
    let (b, sb) = serialize_rust_ast_nit(src, AstNitOptions::default()).unwrap();
    
    assert_eq!(a, b);
    assert_eq!(sa.nodes_emitted, sb.nodes_emitted);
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
