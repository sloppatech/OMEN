## description

**Syntax:**
```rs
fn description(&self) -> &str
```

**Description:**
Returns a static string describing the tool's purpose, specifically fetching readable text from URLs using r.jina.ai when enabled.

**Returns:**
A reference to a string slice containing the functional summary of this web reading tool.

**Example:**
```rs
let help_text = tool.description();
println!("{}", help_text);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ReadUrlTool](ReadUrlTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
