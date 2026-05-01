## execute_command_prompts_when_confirmation_required_and_only_globally_allowed

**Syntax:**
```rs
fn execute_command_prompts_when_confirmation_required_and_only_globally_allowed()
```

**Description:**
Verifies that the `ToolPolicy::decide` method returns a `PromptUser` decision when an `execute_command` tool is called under global security settings requiring confirmation. This test ensures user interaction is mandated even when commands are globally permitted, provided specific confirmation logic applies.

**Parameters:**
None (Unit test function).

**Returns:**
This is a void test function; it asserts expected behavior via unit testing macros rather than returning a value.

**Example:**
```rs
// Minimal usage example within the context of the test suite
let security = base_security(true);
let call = ToolCall {
    name: "execute_command".into(),
    arguments: serde_json::json!({"command": "ls -la"}),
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
- [non_command_tool_prompts_when_confirmation_required](non_command_tool_prompts_when_confirmation_required.md)
- [non_command_tool_autoexec_when_session_allowed](non_command_tool_autoexec_when_session_allowed.md)
- [execute_command_prompts_if_command_not_allowed](execute_command_prompts_if_command_not_allowed.md)
- [execute_command_autoexec_when_confirmation_disabled_and_command_allowed](execute_command_autoexec_when_confirmation_disabled_and_command_allowed.md)
- [execute_command_autoexec_when_confirmation_required_and_session_allowed](execute_command_autoexec_when_confirmation_required_and_session_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
