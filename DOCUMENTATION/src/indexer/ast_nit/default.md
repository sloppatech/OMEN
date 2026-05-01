## default

**Syntax:**
```rs
fn default() -> Self;
```

**Description:**
Returns a new instance of the struct with reasonable default configuration values for AST node processing limits.

**Parameters:**
None

**Example:**
```rs
let config = MyStruct::default();
// config.include_unnamed is false, max_nodes is 50_000, etc.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [AstNitStats](AstNitStats.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [emit_node](emit_node.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
