## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Retrieves a textual explanation of the codebase search tool's capabilities and usage modes.

**Returns:**
A string detailing the 'symbol', 'text', and default 'both' search modes, along with prerequisites like indexing requirements.

**Example:**
```rs
let help_text = searcher.description();
println!("Tool info: {}", help_text);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseSearchTool](CodebaseSearchTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
