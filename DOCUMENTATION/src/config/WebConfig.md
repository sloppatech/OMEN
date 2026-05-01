## WebConfig

**Syntax:**
```rs
pub struct WebConfig {
    pub enabled: bool,
    pub searxng_url: String,
    pub timeout_ms: u64,
    pub min_interval_ms: u64,
    pub cache_ttl_ms: u64,
    pub max_results: usize,
    pub language: Option<String>,
    pub use_jina_reader: bool,
}
```

**Description:**
Represents the configuration settings for the web search integration module. It defines operational parameters including connection targets, performance limits, caching behavior, and optional features like result limiting and specific readers.

**Parameters:**
- `enabled` — Flag indicating whether the web search feature is active.
- `searxng_url` — The base URL of the SearXNG instance to query.
- `timeout_ms` — Maximum time allowed for a single request in milliseconds.
- `min_interval_ms` — Minimum delay between consecutive requests to avoid rate limiting.
- `cache_ttl_ms` — Duration (in milliseconds) that search results remain valid in cache.
- `max_results` — The maximum number of search results to return per query.
- `language` — Optional language code to restrict search results or formatting.
- `use_jina_reader` — Flag to enable the Jina Reader for extracting content from URLs.

**Returns:**
N/A (This is a data structure, not a function).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
- [SelfModConfig](SelfModConfig.md)
<!-- OMEN:SEE_ALSO:END -->
