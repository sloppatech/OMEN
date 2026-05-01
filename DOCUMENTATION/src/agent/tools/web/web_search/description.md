## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Retrieves the text describing the tool's functionality, specifically noting it searches the web via a self-hosted SearXNG instance. It indicates that results are returned as a concise list containing titles, URLs, and snippets.

**Example:**
```rs
// Accessing the description of a web_search instance
let desc = web_search.description();
println!("{}", desc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearxngResponse](SearxngResponse.md)
- [SearxngResult](SearxngResult.md)
- [WebSearchTool](WebSearchTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
