## non_command_tool_autoexec_when_session_allowed

**Syntax:**
```rs
fn non_command_tool_autoexec_when_session_allowed()
```

**Description:**
Verifies that a tool named "read_file" is automatically executed when it is explicitly listed in the `session_allowed_tools` configuration of the security policy. This test confirms the auto-execution behavior for allowed non-command tools during an active session.

**Parameters:**
None (Unit test function).

**Example:**
```rs
// Minimal usage example based on test logic
let mut security = base_security(true);
security.session_allowed_tools.push("read_file".into());
let call = ToolCall {
    name: "read_file".into(),
    arguments: serde_json::json!({"path": "Cargo.toml"}),
    id: "tc-1".into(),
};
assert_eq!(ToolPolicy::decide(&security, &call), ToolPolicyDecision::AutoExecute);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_security](base_security.md)
- [non_command_tool_prompts_when_confirmation_required](non_command_tool_prompts_when_confirmation_required.md)
- [execute_command_prompts_if_command_not_allowed](execute_command_prompts_if_command_not_allowed.md)
- [execute_command_autoexec_when_confirmation_disabled_and_command_allowed](execute_command_autoexec_when_confirmation_disabled_and_command_allowed.md)
- [execute_command_prompts_when_confirmation_required_and_only_globally_allowed](execute_command_prompts_when_confirmation_required_and_only_globally_allowed.md)
- [execute_command_autoexec_when_confirmation_required_and_session_allowed](execute_command_autoexec_when_confirmation_required_and_session_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
