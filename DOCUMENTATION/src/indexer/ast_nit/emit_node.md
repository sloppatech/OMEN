## emit_node

**Syntax:**
```rs
fn emit_node(
    node: Node<'_>,
    source: &[u8],
    options: &AstNitOptions,
    stats: &mut AstNitStats,
    out: &mut String,
) -> Result<()>
```

**Description:**
Recursively emits an AST node as a compact S-expression string into the output buffer. The function enforces limits on total emitted nodes and character count, while filtering based on named child configuration.

**Parameters:**
- `node` — The current AST tree node to process and emit.
- `source` — Source code byte slice used for extracting text content from leaf nodes.
- `options` — Configuration settings controlling filtering, limits, and formatting behavior.
- `stats` — Mutable statistics tracker monitoring emitted counts and truncation flags.
- `out` — Output buffer where the formatted node representation is appended.

**Returns:**
Success upon completing emission or an error if text extraction fails during processing.

**Example:**
```rs
// Initialize stats and options before calling
let mut stats = AstNitStats::default();
let out = &mut String::new();
emit_node(root_node, source_bytes, &options, &mut stats, out)?;
// Output buffer now contains the S-expression tree representation
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [AstNitStats](AstNitStats.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
- [default](default.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
