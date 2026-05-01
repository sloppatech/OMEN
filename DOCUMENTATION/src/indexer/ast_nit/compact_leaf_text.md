## compact_leaf_text

**Syntax:**
```rs
fn compact_leaf_text(text: &str, max_len: usize) -> String;
```

**Description:**
Normalizes whitespace in the input string and truncates it to a specified maximum length, appending an ellipsis if the limit is exceeded.

**Parameters:**
- `text` — The source string to process.
- `max_len` — The maximum allowed character count for the result (excluding the ellipsis).

**Returns:**
A new `String` containing the normalized text, potentially truncated and suffixed with "…".

**Example:**
```rs
let input = "  This   is    a test ";
let result = compact_leaf_text(input, 10);
// Result: "This is a t…"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [default](default.md)
- [AstNitStats](AstNitStats.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [emit_node](emit_node.md)
- [is_lexeme_node](is_lexeme_node.md)
- [escape_quotes](escape_quotes.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
