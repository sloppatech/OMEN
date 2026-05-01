## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Retrieves the human-readable summary explaining the tool's purpose and utility for search operations.

**Returns:**
A string slice containing the static text describing available documentation crates and item counts.

**Example:**
```rs
// Access the description to display in a help dialog
let help_text = tool.description();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsListIngestedTool](DocsListIngestedTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
