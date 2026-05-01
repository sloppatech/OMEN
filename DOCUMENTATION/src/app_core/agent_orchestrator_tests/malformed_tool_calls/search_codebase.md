## search_codebase

**Syntax:**
```rs
async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError>
```

**Description:**
Searches the codebase for instances matching the provided query string, limiting the results to a specified count.

**Parameters:**
- `query` — The search term or regular expression used to find code segments.
- `limit` — The maximum number of resulting matches to return.

**Returns:**
A `Result` containing a vector of strings (`Vec<String>`) representing the found code snippets, or a `DomainError` if the search fails.

**Example:**
```rs
let results = self.search_codebase("async fn", 5).await;
match results {
    Ok(snippets) => println!("Found {} matches.", snippets.len()),
    Err(e) => eprintln!("Search failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmMalformedToolCalls](MockLlmMalformedToolCalls.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
