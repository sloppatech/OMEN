## complete_markdown_text

**Syntax:**
```rs
async fn complete_markdown_text(
    worker_client: &OpenAiCompatClient,
    primary_client: Option<&OpenAiCompatClient>,
    is_worker_remote: bool,
    messages: Vec<Message>,
) -> Option<String>
```

**Description:**
Attempts to generate a response from an LLM using the `worker_client`, with fallback logic to use a `primary_client` if the worker fails and is remote. It processes the raw JSON response to extract the message content, sanitizes it, trims whitespace, and returns the result only if non-empty.

**Parameters:**
- `worker_client` — The primary client used to request completions.
- `primary_client` — An optional fallback client used if the worker fails while running remotely.
- `is_worker_remote` — A boolean flag indicating if the worker is remote; determines whether a fallback attempt occurs on failure.
- `messages` — The vector of LLM messages to be processed by the model.

**Returns:**
The sanitized and trimmed markdown text content from the first available choice in the response, or `None` if generation fails or results in empty content.

**Example:**
```rs
// Example usage within an async context
let result = complete_markdown_text(
    &worker_client,
    Some(&primary_client),
    true,
    vec![Message::user("Summarize this text.")],
).await;

if let Some(markdown) = result {
    println!("Generated Markdown: {}", markdown);
} else {
    eprintln!("Failed to generate response.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
