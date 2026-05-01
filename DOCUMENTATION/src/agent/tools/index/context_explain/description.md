## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a string explaining the last injected Structured Context Package (SCP) for the current session, including its hash and plan summary. This information is useful for auditing why specific context was included in the session.

**Parameters:**
- None

**Returns:**
A reference to a `str` containing the SCP explanation message or an empty string if no SCP has been injected yet.

**Example:**
```rs
let msg = agent_tool.description();
println!("Context Audit: {}", msg);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextExplainTool](ContextExplainTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
