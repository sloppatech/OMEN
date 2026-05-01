## AstNitOptions

**Syntax:**
```rs
pub struct AstNitOptions {
    pub include_unnamed: bool,
    pub max_nodes: usize,
    pub max_output_chars: usize,
    pub max_leaf_text_len: usize,
}
```

**Description:**
Configuration options for the AST Nit serializer to control node inclusion and output truncation.

**Parameters:**
- `include_unnamed` — Include unnamed (punctuation) nodes in the output; defaults to false for compactness.
- `max_nodes` — Maximum number of nodes to serialize before truncating the result.
- `max_output_chars` — Maximum total character count allowed in the output before truncation.
- `max_leaf_text_len` — Maximum length for captured leaf text (identifiers and literals) to prevent excessive memory usage.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [AstNitStats](AstNitStats.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [emit_node](emit_node.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
