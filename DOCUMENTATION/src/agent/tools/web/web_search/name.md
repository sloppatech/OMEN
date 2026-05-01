## name

**Syntax:**
```rs
pub fn name(&self) -> &str;
```

**Description:**
Returns the identifier string for this tool, which is used to reference the `web_search` functionality.

**Parameters:**
None.

**Example:**
```rs
let search_tool = WebSearchTool::new();
if search_tool.name() == "web_search" {
    println!("Web search enabled.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearxngResponse](SearxngResponse.md)
- [SearxngResult](SearxngResult.md)
- [WebSearchTool](WebSearchTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
