## ResearchConfig

**Syntax:**
```rs
pub struct ResearchConfig {
    pub max_sub_queries: usize,
    pub max_sources: usize,
    pub max_source_chars: usize,
}
```

**Description:**
Configuration structure defining the execution limits for a research task. It controls the depth of query generation and the volume of source material processed during research operations.

**Parameters:**
- `max_sub_queries` — Maximum number of sub-queries to generate per research task.
- `max_sources` — Maximum number of unique URLs allowed to be read and summarized.
- `max_source_chars` — Maximum characters to read from each individual source before truncation occurs.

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
