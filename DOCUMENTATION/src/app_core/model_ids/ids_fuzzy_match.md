## ids_fuzzy_match

**Syntax:**
```rs
pub fn ids_fuzzy_match(a: &str, b: &str) -> bool
```

**Description:**
Checks if two string identifiers match by normalizing them and verifying exact equality or containment. Returns false immediately if either normalized identifier is empty.

**Parameters:**
- `a` — The first input string to compare.
- `b` — The second input string to compare.

**Returns:**
`true` if the strings are identical after normalization, or if one contains the other; otherwise `false`.

**Example:**
```rs
// Returns true for exact match after normalization
ids_fuzzy_match("ID_1", "id_1"); 

// Returns true for substring match
ids_fuzzy_match("System_ID_A", "ID_A");

// Returns false for non-matching strings
ids_fuzzy_match("ID_X", "ID_Y");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [norm](norm.md)
- [is_embedding_model_id](is_embedding_model_id.md)
<!-- OMEN:SEE_ALSO:END -->
