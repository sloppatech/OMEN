## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Fetches the content of a specified URL using an HTTP client or Jina AI reader, applying caching and rate limiting controls defined in the configuration. Returns the page text truncated to a maximum character limit if necessary.

**Parameters:**
- `args` — A JSON object containing `url`, optional `use_jina_reader` (boolean), and optional `max_chars` (integer).
- `_security` — Security configuration context (unused by this specific tool logic but required for the signature).
- `config` — The global configuration object determining feature flags, timeouts, cache TTLs, and rate limits.

**Returns:**
The text content of the fetched URL as a `String`, or an error if fetching fails or web tools are disabled.

**Example:**
```rs
// Usage with Jina AI reader and custom character limit
let args = json!({
    "url": "https://example.com",
    "use_jina_reader": true,
    "max_chars": 5000
});
let result = agent.execute(args).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ReadUrlTool](ReadUrlTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
