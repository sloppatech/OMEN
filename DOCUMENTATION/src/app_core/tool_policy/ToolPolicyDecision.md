## ToolPolicyDecision

**Syntax:**
```rs
pub enum ToolPolicyDecision {
    AutoExecute,
    PromptUser,
}
```

**Description:**
Defines the policy decision for how a tool should be executed by an application. It determines whether the action proceeds immediately or requires user confirmation.

**Parameters:**
None (Enum definition).

**Example:**
```rs
// Check if the tool allows automatic execution based on current policy
match tool_policy {
    ToolPolicyDecision::AutoExecute => execute_tool(),
    ToolPolicyDecision::PromptUser => request_user_confirmation(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolPolicy](ToolPolicy.md)
- [decide](decide.md)
<!-- OMEN:SEE_ALSO:END -->
