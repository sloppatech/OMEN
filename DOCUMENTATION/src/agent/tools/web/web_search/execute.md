## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Executes a web search query via SearXNG, handling rate limiting, client-side caching, and result formatting.

**Parameters:**
- `args` — JSON object containing parameters such as `query`, `max_results`, `language`, or custom SearXNG options.
- `_security` — Security configuration instance (passed for interface compatibility).
- `config` — Application configuration controlling timeouts, cache TTL, and request rate limits.

**Returns:**
Formatted text string listing search results (titles, URLs, snippets) on success; an error description if the service is unavailable or returns a failure status.

**Example:**
```rs
let args = serde_json::json!({
    "query": "rust async programming",
    "max_results": 5,
    "language": "en"
});
let results = tool.execute(args, &security, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearxngResponse](SearxngResponse.md)
- [SearxngResult](SearxngResult.md)
- [WebSearchTool](WebSearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
