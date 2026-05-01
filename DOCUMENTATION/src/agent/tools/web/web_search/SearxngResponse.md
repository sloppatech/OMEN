## SearxngResponse

**Syntax:**
```rs
pub struct SearxngResponse {
    pub results: Vec<SearxngResult>,
}
```

**Description:**
Represents the aggregate response from a Searxng web search query, containing a collection of individual search results. The `results` vector is initialized as empty by default if no data is present.

**Parameters:**
- N/A (Struct definition)

**Returns:**
N/A

**Example:**
```rs
let response = SearxngResponse {
    results: vec![SearxngResult { title: "Example".to_string(), url: "...".to_string() }],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearxngResult](SearxngResult.md)
- [WebSearchTool](WebSearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
