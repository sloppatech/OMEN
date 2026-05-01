## DocsListIngestedTool

**Syntax:**
```rs
pub struct DocsListIngestedTool;
```

**Description:**
A marker type representing a tool used to list documentation that has been ingested by the agent. This empty struct acts as a unique identifier for the `DocsListIngestedTool` functionality within the system's architecture.

**Parameters:**
None.

**Example:**
```rs
// Usage typically involves pattern matching or passing this type
let tool = DocsListIngestedTool;
match tool {
    // Logic to handle listing ingested docs
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
