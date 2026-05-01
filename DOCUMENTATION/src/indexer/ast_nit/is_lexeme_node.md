## is_lexeme_node

**Syntax:**
```rs
fn is_lexeme_node(kind: &str) -> bool
```

**Description:**
Returns `true` if the provided node kind represents a lexeme token (such as identifiers, literals, or boolean constants), and `false` otherwise. This function validates whether a given string matches specific AST node types considered as lexical elements.

**Parameters:**
- `kind` — A string slice representing the type of an AST node to check against known lexeme categories.

**Returns:**
A boolean value indicating whether the node kind is recognized as a lexeme node.

**Example:**
```rs
// Check if "integer_literal" is considered a lexeme node
let is_lex = is_lexeme_node("integer_literal"); // Returns true

// Check if an unknown type is not a lexeme node
let is_not_lex = is_lexeme_node("unknown_type"); // Returns false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitOptions](AstNitOptions.md)
- [default](default.md)
- [AstNitStats](AstNitStats.md)
- [serialize_rust_ast_nit](serialize_rust_ast_nit.md)
- [emit_node](emit_node.md)
- [compact_leaf_text](compact_leaf_text.md)
- [escape_quotes](escape_quotes.md)
- [rust_ast_nit_is_deterministic](rust_ast_nit_is_deterministic.md)
<!-- OMEN:SEE_ALSO:END -->
