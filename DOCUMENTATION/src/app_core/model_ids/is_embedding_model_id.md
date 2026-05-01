## is_embedding_model_id

**Syntax:**
```rs
pub fn is_embedding_model_id(model_id: &str, configured_embedding_model: &str) -> bool
```

**Description:**
Checks if the provided `model_id` corresponds to a configured embedding model using fuzzy matching logic. This function delegates the comparison to `ids_fuzzy_match`.

**Parameters:**
- `model_id` — The identifier string of the model being checked.
- `configured_embedding_model` — The identifier string of the currently configured embedding model.

**Returns:**
`true` if the `model_id` fuzzy matches the `configured_embedding_model`; otherwise, `false`.

**Example:**
```rs
// Check if a specific ID is an active embedding model
let is_valid = app_core::is_embedding_model_id("llama-2-7b", "embed-model-v1");
if !is_valid {
    // Handle mismatch logic
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ids_fuzzy_match](ids_fuzzy_match.md)
- [norm](norm.md)
<!-- OMEN:SEE_ALSO:END -->
