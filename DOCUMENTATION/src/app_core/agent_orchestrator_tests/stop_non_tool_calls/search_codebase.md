## search_codebase

**Syntax:**
```rs
async fn search_codebase(&self, _query: &str, _limit: usize) -> Result<Vec<String>, DomainError>
```

**Description:**
A test implementation of the codebase search tool. It ignores input parameters and consistently returns an empty result set for mocking purposes within orchestrator tests.

**Parameters:**
- `_query` — The search query string (currently unused).
- `_limit` — The maximum number of results to return (currently unused).

**Returns:**
A `Result` containing a vector of strings, which is always an empty list on success.

**Example:**
```rs
let results = agent.search_codebase("find me", 10).await?;
assert!(results.is_empty());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlmStop](MockLlmStop.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
- [unload_model](unload_model.md)
<!-- OMEN:SEE_ALSO:END -->
