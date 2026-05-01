## apply_load_profile_for_model

**Syntax:**
```rs
pub fn apply_load_profile_for_model(&mut self, model_id: &str) -> LlmResolvedLoadConfig
```

**Description:**
Resolves the load profile for the specified model and applies the resulting configuration to this instance. It updates the current `context_length` and `kv_cache_offload` fields with the resolved values.

**Parameters:**
- `model_id` — The identifier of the model to resolve and apply the load profile for.

**Returns:**
The resolved `LlmResolvedLoadConfig` containing the computed settings for the specified model.

**Example:**
```rs
let mut config = LlmConfig::default();
let resolved = config.apply_load_profile_for_model("gpt-4");
// `config` now contains the updated context_length and kv_cache_offload values
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmResolvedLoadConfig](LlmResolvedLoadConfig.md)
- [resolve_load_profile](resolve_load_profile.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
<!-- OMEN:SEE_ALSO:END -->
