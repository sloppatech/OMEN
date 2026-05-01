## serialize_rust_ast_nit

**Syntax:**
```rs
pub fn serialize_rust_ast_nit(source: &str, options: AstNitOptions) -> Result<(String, AstNitStats)>
```

**Description:**
Parses the provided Rust source code into an AST and serializes it according to the specified configuration. Handles output truncation based on character limits defined in `options`.

**Parameters:**
- `source` — Raw Rust source code text to be parsed and serialized.
- `options` — Configuration settings controlling parsing behavior, output length, and stats collection.

**Returns:**
A `Result` containing a tuple: the first element is the serialized AST string (potentially truncated), and the second is an `AstNitStats` struct detailing node counts and truncation flags.

**Example:**
```rs
let result = serialize_rust_ast_nit("fn main() {}", options);
if let Ok((output, stats)) = result {
    // process output and stats
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [AstNitStats](AstNitStats.md)
- [emit_node](emit_node.md)
- [default](default.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
