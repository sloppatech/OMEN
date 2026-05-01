## generate_sub_queries

**Syntax:**  
```rs
async fn generate_sub_queries(config: &Config, topic: &str, max_queries: usize) -> Result<Vec<String>>
```

**Description:** Generates a specified number of distinct web search queries for thorough research on a given topic using an LLM.  

**Parameters:**  
- `config` — Configuration settings required to interact with the LLM service.  
- `topic` — The subject matter to research, used in generating relevant queries.  
- `max_queries` — Maximum number of distinct queries to generate; ensures output volume control.  

**Returns:** A vector of trimmed and formatted query strings on success, or an error if the LLM call fails.  

**Example:**  
```rs
let queries = generate_sub_queries(&config, "AI ethics", 5).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [research_llm_complete](research_llm_complete.md)
- [do_llm_complete](do_llm_complete.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
