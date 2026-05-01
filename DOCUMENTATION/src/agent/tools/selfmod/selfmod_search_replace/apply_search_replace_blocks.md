## apply_search_replace_blocks

**Syntax:**
```rs
pub fn apply_search_replace_blocks(
    path: &str,
    old_content: &str,
    blocks: &[serde_json::Value],
) -> anyhow::Result<String>
```

**Description:**
Applies a series of search-and-replace operations to file content based on JSON-defined blocks. It validates the input structure and ensures each "search" string matches exactly one location in the text before performing the replacement, returning an error if ambiguity or missing data is detected.

**Parameters:**
- `path` — The file path or identifier used for generating descriptive error messages.
- `old_content` — The original content of the file to be modified.
- `blocks` — A slice of JSON values where each value must contain "search" and "replace" string fields defining the operation.

**Returns:**
The resulting string with all valid replacements applied, or an `anyhow::Error` describing validation failures such as missing fields, empty search strings, zero matches (text not found), or multiple matches (ambiguous text).

**Example:**
```rs
// Assuming blocks contains: [{"search": "old code", "replace": "new code"}]
let new_content = apply_search_replace_blocks(
    "src/main.rs", 
    "fn main() { old code }", 
    &[serde_json::json!({"search": "old code", "replace": "new code"})]
)?; 
// Returns: "fn main() { new code }"
```
