## escape_quotes

**Syntax:**
```rs
pub fn escape_quotes(s: &str) -> String
```

**Description:**
Escapes backslashes and double quotes within a string by replacing `\` with `\\` and `"` with `\"`. This ensures the resulting string is safe for inclusion in JSON or similar formats.

**Parameters:**
- `s` — The input string containing characters to be escaped.

**Returns:**
A new `String` where all backslashes and double quotes have been replaced with their escaped equivalents.

**Example:**
```rs
let input = r#"Path: "C:\Users\Name""#;
let output = escape_quotes(input);
// output: Path: \"C:\\Users\\Name\"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [default](default.md)
- [AstNitStats](AstNitStats.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [emit_node](emit_node.md)
- [is_lexeme_node](is_lexeme_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
