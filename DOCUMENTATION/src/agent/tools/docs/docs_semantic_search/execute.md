## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Performs a semantic search against the configured vector database for documentation snippets based on a provided query string. It respects configuration flags to verify that both the vector store and embedding ingestion are active before searching.

**Parameters:**
- `args` — A JSON object containing optional parameters:
  - `query` (string, required): The search term or natural language question.
  - `max_results` (integer, optional): Maximum number of results to return (clamped between 1 and 25). Defaults to `config.docs.vectordb_top_k`.
  - `scope` (string, optional): Filter by scope (`"global"` or `"project"`). Defaults to `"any"`.
  - `crate` (string, optional): Filter results by a specific crate name.
- `_security` — Security configuration (not used in this function).
- `config` — The application configuration containing database settings and LLM client details.

**Returns:**
A formatted string containing the query summary and a numbered list of matching documentation hits, including scope, crate, path, kind, relevance score, and a truncated text snippet. If no results are found or prerequisites fail, returns a descriptive status message.

**Example:**
```rs
// Search for "error handling" within the "my_project" crate, limiting to 5 results
let args = serde_json::json!({
    "query": "error handling",
    "crate": "my_project",
    "max_results": 5,
    "scope": "project"
});
let result = tool.execute(args, &security_config, &app_config).await?;
// result contains formatted search hits or a message indicating no matches.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSemanticSearchTool](DocsSemanticSearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
