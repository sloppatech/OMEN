## research_llm_complete

**Syntax:**
```rs
async fn research_llm_complete(config: &Config, messages: Vec<serde_json::Value>) -> Result<String>
```

**Description:**
Initiates an LLM completion request using the configured worker settings and returns the response string. If the initial request fails due to a mismatch with the primary host or port, it automatically retries the request against the fallback configuration defined in `config.llm`.

**Parameters:**
- `config` — A reference to the application `Config` structure containing global LLM settings and worker definitions.
- `messages` — A vector of JSON values representing the conversation history or prompt messages for the model.

**Returns:**
A string containing the generated response from the LLM, wrapped in a `Result`.

**Example:**
```rs
let result = research_llm_complete(&app_config, vec![prompt_message]).await;
match result {
    Ok(response) => println!("{}", response),
    Err(e) => eprintln!("Research failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [do_llm_complete](do_llm_complete.md)
- [generate_sub_queries](generate_sub_queries.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
