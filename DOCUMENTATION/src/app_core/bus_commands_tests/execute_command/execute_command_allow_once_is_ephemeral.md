## execute_command_allow_once_is_ephemeral

**Syntax:**
```rs
async fn execute_command_allow_once_is_ephemeral()
```

**Description:**
Verifies that the "allow once" permission for a command is automatically revoked after the `execute_command` tool batch confirmation is processed.

**Parameters:**
None (This is an integration test function).

**Example:**
```rs
// Minimal usage example in a test module
#[tokio::test]
async fn execute_command_allow_once_is_ephemeral() {
    // Test implementation validates ephemeral security state after execution
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [execute_command_allow_session_persists_command_base](execute_command_allow_session_persists_command_base.md)
<!-- OMEN:SEE_ALSO:END -->
