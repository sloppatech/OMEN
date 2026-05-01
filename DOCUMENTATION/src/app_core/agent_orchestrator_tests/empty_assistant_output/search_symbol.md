## search_symbol

**Syntax:**
```rs
async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError>
```

**Description:**
Asynchronously searches for symbols matching a given name within the agent context. Returns an empty vector by default in testing environments.

**Parameters:**
- `name` — The name of the symbol to search for.

**Returns:**
A `Result` containing either a vector of strings (`Vec<String>`) representing found symbols, or a `DomainError` if the search fails.

**Example:**
```rs
let results = agent_orchestrator.search_symbol("user_input").await;
match results {
    Ok(symbols) => println!("Found {} symbols.", symbols.len()),
    Err(e) => eprintln!("Search failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EmptyMode](EmptyMode.md)
- [MockLlmEmptyAssistant](MockLlmEmptyAssistant.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
