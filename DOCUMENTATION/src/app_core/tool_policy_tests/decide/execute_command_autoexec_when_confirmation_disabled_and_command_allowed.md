## execute_command_autoexec_when_confirmation_disabled_and_command_allowed

**Syntax:**
```rs
fn execute_command_autoexec_when_confirmation_disabled_and_command_allowed()
```

**Description:**  
Verifies that the tool policy returns `AutoExecute` when command execution is allowed and user confirmation is disabled.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage example (Rust test harness context)
#[test]
fn execute_command_autoexec_when_confirmation_disabled_and_command_allowed() {
    let security = base_security(false);
    let call = ToolCall {
        name: "execute_command".into(),
        arguments: serde_json::json!({"command": "ls -la"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::AutoExecute
    );
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_security](base_security.md)
- [non_command_tool_prompts_when_confirmation_required](non_command_tool_prompts_when_confirmation_required.md)
- [non_command_tool_autoexec_when_session_allowed](non_command_tool_autoexec_when_session_allowed.md)
- [execute_command_prompts_if_command_not_allowed](execute_command_prompts_if_command_not_allowed.md)
- [execute_command_prompts_when_confirmation_required_and_only_globally_allowed](execute_command_prompts_when_confirmation_required_and_only_globally_allowed.md)
- [execute_command_autoexec_when_confirmation_required_and_session_allowed](execute_command_autoexec_when_confirmation_required_and_session_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
