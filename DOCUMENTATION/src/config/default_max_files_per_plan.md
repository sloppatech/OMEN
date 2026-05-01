## default_max_files_per_plan

**Syntax:**
```rs
fn default_max_files_per_plan() -> usize
```

**Description:**
Returns the hardcoded default limit for the maximum number of files permitted per plan.

**Returns:**
A `usize` value representing the default file capacity (2).

**Example:**
```rs
let max_allowed = default_max_files_per_plan();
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
