## non_command_tool_prompts_when_confirmation_required

**Description:**
This test verifies that the `ToolPolicy` returns a `PromptUser` decision when a tool call (such as reading a file) is made and security confirmation is required. It ensures the system correctly prompts the user before executing potentially sensitive operations on non-command tools.

**Example:**
```rs
// Minimal usage example demonstrating the prompt requirement logic
let call = ToolCall {
    name: "read_file".into(),
    arguments: serde_json::json!({"path": "Cargo.toml"}),
    id: "tc-1".into(),
};

assert_eq!(
    ToolPolicy::decide(&security, &call),
    ToolPolicyDecision::PromptUser
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_security](base_security.md)
- [non_command_tool_autoexec_when_session_allowed](non_command_tool_autoexec_when_session_allowed.md)
- [execute_command_prompts_if_command_not_allowed](execute_command_prompts_if_command_not_allowed.md)
- [execute_command_autoexec_when_confirmation_disabled_and_command_allowed](execute_command_autoexec_when_confirmation_disabled_and_command_allowed.md)
- [execute_command_prompts_when_confirmation_required_and_only_globally_allowed](execute_command_prompts_when_confirmation_required_and_only_globally_allowed.md)
- [execute_command_autoexec_when_confirmation_required_and_session_allowed](execute_command_autoexec_when_confirmation_required_and_session_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
