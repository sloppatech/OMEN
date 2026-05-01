## AstNitStats

**Syntax:**
```rs
pub struct AstNitStats {
    pub nodes_emitted: usize,
    pub truncated_by_nodes: bool,
    pub truncated_by_chars: bool,
}
```

**Description:**
Holds statistical metrics regarding AST node emission limits and truncation states.

**Example:**
```rs
let stats = AstNitStats {
    nodes_emitted: 500,
    truncated_by_nodes: false,
    truncated_by_chars: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [default](default.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [emit_node](emit_node.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
