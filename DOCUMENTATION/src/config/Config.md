## Config

**Syntax:**
```rs
pub struct Config {
    pub llm: LlmConfig,
    pub security: SecurityConfig,
    pub ui: UiConfig,
    #[serde(default)]
    pub selfmod: SelfModConfig,
    // ... (10 more optional fields)
}
```

**Description:**
Represents the top-level application configuration containing settings for LLMs, security, UI, and various optional subsystems like storage or plugins. Fields with `#[serde(default)]` are optional and default to their type's zero value if omitted in serialization.

**Parameters:**
- None (Struct definition).

**Returns:**
N/A (Data structure only).

**Example:**
```rs
// Minimal configuration usage
let config = Config {
    llm: LlmConfig::default(),
    security: SecurityConfig::default(),
    ui: UiConfig::default(),
    ..Default::default() // Initializes all #[serde(default)] fields automatically
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpConfig](McpConfig.md)
- [SelfModConfig](SelfModConfig.md)
- [ContextPipelineConfig](ContextPipelineConfig.md)
- [PluginsConfig](PluginsConfig.md)
- [SnippetsConfig](SnippetsConfig.md)
- [ResearchConfig](ResearchConfig.md)
- [LlmConfig](LlmConfig.md)
- [UiConfig](UiConfig.md)
<!-- OMEN:SEE_ALSO:END -->
