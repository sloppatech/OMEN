## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Executes a fuzzy search on code symbols and full-text chunks within the configured storage backend. It supports filtering by path and limiting results, returning formatted search outputs or an error if Postgres is not used.

**Parameters:**
- `args` — A JSON object containing:
  - `query` (string): The search term; must not be empty.
  - `mode` (string, optional): Search scope (`"symbol"`, `"text"`, or `"both"`), defaults to `"both"`.
  - `path_filter` (string, optional): Substring filter for code paths.
  - `max_results` (integer, optional): Maximum rows to return (clamped between 1 and 50), defaults to 10.
- `_security` — Unused security configuration reference.
- `config` — Application configuration providing storage backend details and connection parameters.

**Returns:**
A formatted string containing search results for symbols and/or code chunks, or an error message indicating the query was invalid or no Postgres backend is configured.

**Example:**
```rs
// Search for "function" in all symbols, limiting to 5 results
let args = json!({
    "query": "function",
    "mode": "symbol",
    "max_results": 5
});

let result = tool.execute(args, &security, config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [schema](schema.md)
- [CodebaseSearchTool](CodebaseSearchTool.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
