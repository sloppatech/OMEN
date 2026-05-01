## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Returns a new instance of the configuration struct populated with sensible defaults for all sub-configurations (LLM, UI, security, etc.). This function serves as the standard factory for initializing a fresh application state.

**Parameters:**
None.

**Example:**
```rs
// Initialize a default configuration structure
let config = Config::default();
println!("Default LLM model: {}", config.llm.model);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpConfig](McpConfig.md)
- [default](default.md)
- [SelfModConfig](SelfModConfig.md)
- [default](default_2.md)
- [ContextPipelineConfig](ContextPipelineConfig.md)
- [default](default_3.md)
- [PluginsConfig](PluginsConfig.md)
- [default](default_4.md)
<!-- OMEN:SEE_ALSO:END -->
