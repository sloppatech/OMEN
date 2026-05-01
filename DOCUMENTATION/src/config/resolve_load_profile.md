## resolve_load_profile

**Syntax:**
```rs
pub fn resolve_load_profile(&self, model_id: &str) -> LlmResolvedLoadConfig
```

**Description:**
Resolves the final load configuration for a specified model by merging default settings with an optional matching load profile. If a profile matches the provided model ID, its explicit values override the instance defaults.

**Parameters:**
- `model_id` — The identifier of the model to resolve the configuration for.

**Returns:**
`LlmResolvedLoadConfig` — The resolved configuration combining instance defaults with any matching profile's explicit settings.

**Example:**
```rs
let config = config_manager.resolve_load_profile("llama-3-70b");
println!("Loaded profile: {:?}", config.profile_name);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmResolvedLoadConfig](LlmResolvedLoadConfig.md)
- [matches_model](matches_model.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
<!-- OMEN:SEE_ALSO:END -->
