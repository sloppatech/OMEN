[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## set_structured_context_prompt

**Syntax:**
```rs
pub fn set_structured_context_prompt(&mut self, prompt: Option<String>)
```

**Description:**
Replaces the existing structured context injection message in the session history with a new one. It ensures that the new context is inserted immediately after any Tool Router guidance while removing previous injections marked with `[SCP]`.

**Parameters:**
- `prompt` — An optional string containing the new structured context content to inject into the system prompt.

**Returns:**
None.

**Example:**
```rs
// Inject a new structured context instruction
session.set_structured_context_prompt(Some("[SCP] You must output JSON only.".to_string()));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cap_history](cap_history.md)
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
<!-- OMEN:SEE_ALSO:END -->
