## model_pattern_matches

**Syntax:**
```rs
fn model_pattern_matches(pattern: &str, model_id: &str) -> bool
```

**Description:**
Determines whether a given `model_id` matches a specified `pattern`, supporting exact matches, wildcard expansion, case-insensitive normalization, and substring containment.

**Parameters:**
- `pattern` — The pattern string to match against, which may include wildcards or normalization rules.
- `model_id` — The identifier string of the model to evaluate.

**Returns:**
`true` if the `model_id` matches the `pattern` according to the evaluation rules; `false` otherwise.

**Example:**
```rs
let matches = model_pattern_matches("gpt-*", "gpt-4");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wildcard_match](wildcard_match.md)
- [normalize_model_id](normalize_model_id.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
<!-- OMEN:SEE_ALSO:END -->
