## do_llm_complete

**Syntax:**
```rs
async fn do_llm_complete(llm: &crate::config::LlmConfig, messages: &[serde_json::Value]) -> Result<String>
```

**Description:**
Sends a non-streaming request to an LLM endpoint using the provided configuration and message history. It returns the content of the first response choice as a `String`.

**Parameters:**
- `llm` — A reference to the `LlmConfig` struct containing connection details (host, port), model name, and temperature settings.
- `messages` — A slice of JSON values representing the conversation history or prompt messages.

**Returns:**
The content of the LLM's response message, extracted from the first choice in the returned JSON payload.

**Example:**
```rs
// Usage within an async context
let config = LlmConfig { host: "localhost", port: 8080, model: "gpt-3.5-turbo", temperature: 0.7 };
let msgs = vec![serde_json::json!({"role": "user", "content": "Hello"})];

match do_llm_complete(&config, &msgs).await {
    Ok(response) => println!("LLM said: {}", response),
    Err(e) => eprintln!("Request failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [research_llm_complete](research_llm_complete.md)
- [generate_sub_queries](generate_sub_queries.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
