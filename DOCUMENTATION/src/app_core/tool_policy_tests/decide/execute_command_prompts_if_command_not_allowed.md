## execute_command_prompts_if_command_not_allowed

**Syntax:**
```rs
fn execute_command_prompts_if_command_not_allowed()
```

**Description:**
This test function verifies that the `ToolPolicy::decide` method returns a `PromptUser` decision when an untrusted or restricted security context attempts to execute a command with dangerous arguments (e.g., `rm -rf /`). It confirms that user intervention is required for potentially destructive operations under current security policies.

**Parameters:**
None

**Returns:**
This is a test function and does not return a value; it asserts specific behavior via the testing framework.

**Example:**
```rs
// Minimal usage example within a test suite context
fn main() {
    execute_command_prompts_if_command_not_allowed();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_security](base_security.md)
- [non_command_tool_prompts_when_confirmation_required](non_command_tool_prompts_when_confirmation_required.md)
- [non_command_tool_autoexec_when_session_allowed](non_command_tool_autoexec_when_session_allowed.md)
- [execute_command_autoexec_when_confirmation_disabled_and_command_allowed](execute_command_autoexec_when_confirmation_disabled_and_command_allowed.md)
- [execute_command_prompts_when_confirmation_required_and_only_globally_allowed](execute_command_prompts_when_confirmation_required_and_only_globally_allowed.md)
- [execute_command_autoexec_when_confirmation_required_and_session_allowed](execute_command_autoexec_when_confirmation_required_and_session_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
