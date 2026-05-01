## SecurityConfig

**Syntax:**
```rs
pub struct SecurityConfig {
    pub allowed_commands: Vec<String>,
    pub require_confirmation: bool,
    pub restrict_to_cwd: bool,
    #[serde(skip)]
    pub session_allowed_commands: Vec<String>,
    #[serde(skip)]
    pub session_allowed_tools: Vec<String>,
    pub session_allow_unsafe_selfmod: bool,
    pub max_steps: usize,
}
```

**Description:**
Represents the configuration settings for runtime security controls, including command restrictions, confirmation requirements, and step limits. It distinguishes between persistent configuration fields and transient session-specific overrides that are not serialized to disk.

**Parameters:**
- `allowed_commands` — List of specific commands explicitly permitted for execution.
- `require_confirmation` — If true, forces user confirmation before executing risky operations.
- `restrict_to_cwd` — If true, limits command execution strictly to the current working directory.
- `session_allowed_commands` — Runtime list of additional allowed commands (not persisted).
- `session_allowed_tools` — Runtime list of additional allowed tools (not persisted).
- `session_allow_unsafe_selfmod` — Escape hatch flag allowing direct repository mutation primitives even when self-modification gating is active.
- `max_steps` — Maximum number of execution steps allowed in a single session.

**Returns:**
N/A (Data structure declaration only).

**Example:**
```rs
// Initialize a secure configuration with strict command restrictions
let config = SecurityConfig {
    allowed_commands: vec!["git".to_string(), "cargo".to_string()],
    require_confirmation: true,
    restrict_to_cwd: true,
    session_allowed_commands: vec![],
    session_allowed_tools: vec![],
    session_allow_unsafe_selfmod: false,
    max_steps: 100,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
