## SelfModConfig

**Syntax:**
```rs
pub struct SelfModConfig {
    pub enabled: bool,
    pub default_validation: String,
    pub apply_strategy_default: String,
}
```

**Description:**
Configuration struct controlling behavior for repository-mutating operations and self-modification workflows. It determines whether mutations are gated through a planning phase and sets defaults for validation and application strategies.

**Parameters:**
- `enabled` — If true, repo-mutating primitives (`write_file`, `search_replace`, `append_file`) must go through `selfmod_plan` + `selfmod_apply`.
- `default_validation` — Default validation mode: either `targeted_then_full` or `full_only`.
- `apply_strategy_default` — Default application strategy: either `inplace` or `git_worktree`.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
