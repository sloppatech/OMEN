## summarize_source

**Syntax:**
```rs
async fn summarize_source(
    config: &Config,
    url: &str,
    content: &str,
    topic: &str
) -> Result<String>
```

**Description:**
Constructs a prompt for the research LLM to extract and summarize key facts, data, and claims relevant to a specific topic from provided web content. It delegates the actual generation to `research_llm_complete`.

**Parameters:**
- `config` — The configuration object containing LLM settings and API credentials.
- `url` — The source URL of the content being analyzed.
- `content` — The raw text content extracted from the source URL.
- `topic` — The specific research topic or query to focus the summary on.

**Returns:**
A `Result<String>` containing the LLM-generated summary as a string if successful, or an error description if the request fails.

**Example:**
```rs
let result = summarize_source(&config, "https://example.com/article", &web_content, "AI regulations").await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [research_llm_complete](research_llm_complete.md)
- [do_llm_complete](do_llm_complete.md)
- [generate_sub_queries](generate_sub_queries.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
