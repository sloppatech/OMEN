## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates and returns an instance of the configuration structure, initializing all nested components with standard sensible default values.

**Parameters:**
None

**Returns:**
A fully initialized `Self` (Configuration) struct containing default settings for all subsystems.

**Example:**
```rs
let config = Config::default();
// Use config.llm or config.ui to access the initial settings
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpConfig](McpConfig.md)
- [default](default.md)
- [EpistemicPolicyConfig](EpistemicPolicyConfig.md)
- [default](default_2.md)
- [SelfModConfig](SelfModConfig.md)
- [default](default_3.md)
- [ContextPipelineConfig](ContextPipelineConfig.md)
- [default](default_4.md)
<!-- OMEN:SEE_ALSO:END -->
