## base_security

**Syntax:**
```rs
fn base_security(require_confirmation: bool) -> SecurityConfig
```

**Description:**
Creates a default `SecurityConfig` with restricted command permissions and configurable confirmation requirements. This function initializes a safe execution environment by allowing only the "ls" command by default.

**Parameters:**
- `require_confirmation` — A boolean flag indicating whether user interaction is required before executing commands.

**Returns:**
A fully initialized `SecurityConfig` instance configured with a maximum of 50 steps, no working directory restrictions, and empty session-specific allowlists.

**Example:**
```rs
// Initialize a safe config requiring confirmation for all actions
let config = base_security(true);
assert!(config.require_confirmation == true);
assert!(config.allowed_commands.len() == 1);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [non_command_tool_prompts_when_confirmation_required](non_command_tool_prompts_when_confirmation_required.md)
- [non_command_tool_autoexec_when_session_allowed](non_command_tool_autoexec_when_session_allowed.md)
- [execute_command_prompts_if_command_not_allowed](execute_command_prompts_if_command_not_allowed.md)
- [execute_command_autoexec_when_confirmation_disabled_and_command_allowed](execute_command_autoexec_when_confirmation_disabled_and_command_allowed.md)
- [execute_command_prompts_when_confirmation_required_and_only_globally_allowed](execute_command_prompts_when_confirmation_required_and_only_globally_allowed.md)
- [execute_command_autoexec_when_confirmation_required_and_session_allowed](execute_command_autoexec_when_confirmation_required_and_session_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
