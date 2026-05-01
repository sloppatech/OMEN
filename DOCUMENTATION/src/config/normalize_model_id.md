## normalize_model_id

**Syntax:**
```rs
fn normalize_model_id(value: &str) -> String
```

**Description:**
Filters the input string to retain only ASCII alphanumeric characters, effectively stripping whitespace, punctuation, and non-ASCII symbols.

**Parameters:**
- `value` — The input string containing characters to be normalized.

**Returns:**
A new `String` containing only the alphanumeric characters from `value` in their original order.

**Example:**
```rs
let id = normalize_model_id("model-v2.0_beta!");
assert_eq!(id, "modelv20beta");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [VerifierEndpoint](VerifierEndpoint.md)
- [EpistemicPolicyConfig](EpistemicPolicyConfig.md)
<!-- OMEN:SEE_ALSO:END -->
