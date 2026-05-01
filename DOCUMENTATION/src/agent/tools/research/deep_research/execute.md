## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Orchestrates a deep research process by generating sub-queries for a topic, searching the web in parallel to find sources, summarizing each source via an LLM gate, and synthesizing a final report with citations.

**Parameters:**
- `args` — A JSON object containing `topic` (required), `max_sub_queries` (optional, clamped 1–10), and `max_sources` (optional, clamped 1–20).
- `security` — Configuration used to enforce security policies during web tool execution.
- `config` — Global configuration settings controlling feature flags, limits for sub-queries/sources/chars, and LLM parameters.

**Returns:**
A formatted Markdown string containing the research report title, synthesized content, and a numbered list of source URLs.

**Example:**
```rs
let args = serde_json::json!({
    "topic": "Rust async runtime performance",
    "max_sub_queries": 3,
    "max_sources": 5
});
let report = deep_research_tool.execute(args, &security_config, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [generate_sub_queries](generate_sub_queries.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [do_llm_complete](do_llm_complete.md)
- [research_llm_complete](research_llm_complete.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
