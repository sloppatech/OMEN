## norm

**Syntax:**
```rs
fn norm(s: &str) -> String
```

**Description:**
Normalizes a string value by trimming whitespace and converting all characters to lowercase.

**Parameters:**
- `s` — The input string slice to normalize.

**Returns:**
A new `String` containing the trimmed, lowercased version of the input.

**Example:**
```rs
let normalized = norm("  Model_ID_123 "); // returns "model_id_123"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ids_fuzzy_match](ids_fuzzy_match.md)
- [is_embedding_model_id](is_embedding_model_id.md)
<!-- OMEN:SEE_ALSO:END -->
