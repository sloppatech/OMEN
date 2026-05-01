## inject_system_nudge

**Syntax:**
```rs
pub fn inject_system_nudge(&mut self, content: String)
```

**Description:**
Appends a new message with the "system" role to the session history.

**Parameters:**
- `content` — The string text to be included in the system message.

**Example:**
```rs
session.inject_system_nudge("Reminder: Always respond in Markdown.".to_string());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [set_epistemic_policy_config](set_epistemic_policy_config.md)
- [set_context_assembly_config](set_context_assembly_config.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
