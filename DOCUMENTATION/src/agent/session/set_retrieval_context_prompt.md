## set_retrieval_context_prompt

**Syntax:**
```rs
fn set_retrieval_context_prompt(&mut self, context: Option<String>)
```

**Description:**
Injects semantic search results from past sessions into the conversational history as a read-only system notice. This informs the agent about background reference material without treating it as part of the active conversation flow.

**Parameters:**
- `context` — An optional string containing the raw retrieved text context to be included in the prompt. If `None`, only internal artifacts are cleared, and no system message is added.

**Example:**
```rs
// Set a retrieval context using an Option<String>
session.set_retrieval_context_prompt(Some("The user previously mentioned preferring blue widgets.".to_string()));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [cap_history](cap_history.md)
- [Session](Session.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [set_context_assembly_config](set_context_assembly_config.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
