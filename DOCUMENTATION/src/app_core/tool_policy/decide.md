## decide

**Syntax:**
```rs
pub fn decide(security: &SecurityConfig, call: &ToolCall) -> ToolPolicyDecision
```

**Description:**
Determines whether a specific tool invocation should be automatically executed or require user confirmation based on the current security configuration and tool-specific rules.

**Parameters:**
- `security` — A reference to the `SecurityConfig` containing policy settings like allowed commands, session allowlists, and confirmation requirements.
- `call` — A reference to the `ToolCall` representing the tool name and arguments being invoked.

**Returns:**
A `ToolPolicyDecision` enum value indicating either `AutoExecute` (proceed immediately) or `PromptUser` (require user approval).

**Example:**
```rs
// If 'execute_command' is called with "ls -l" and it's not in the allowed list, this returns PromptUser.
let decision = decide(&config, &tool_call); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolPolicyDecision](ToolPolicyDecision.md)
- [ToolPolicy](ToolPolicy.md)
<!-- OMEN:SEE_ALSO:END -->
