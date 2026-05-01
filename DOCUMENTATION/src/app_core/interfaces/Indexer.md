## Indexer

**Syntax:**
```rs
pub trait Indexer: Send + Sync {
    async fn index_codebase(&self) -> Result<(), DomainError>;
    async fn search_codebase(&self, query: &str, limit: usize) -> Result<Vec<String>, DomainError>;
    async fn search_symbol(&self, name: &str) -> Result<Vec<String>, DomainError>;
    async fn generate_repo_map(&self) -> Result<String, DomainError>;
    fn is_indexed(&self) -> bool;
}
```

**Description:**
Defines the contract for asynchronous codebase indexing and search operations. Implementations must support thread safety (`Send + Sync`) to operate concurrently across different execution contexts.

**Parameters:**
- `&self` — The instance of the indexer performing the operation.
- `query: &str` — The text string to match against indexed content (Search Codebase).
- `limit: usize` — Maximum number of results to return from a search query.
- `name: &str` — The symbol identifier to locate within the codebase.

**Returns:**
- **index_codebase**: Returns `Result<(), DomainError>` indicating success or an indexing failure.
- **search_codebase**: Returns `Result<Vec<String>, DomainError>` containing a list of matching file paths or snippets.
- **search_symbol**: Returns `Result<Vec<String>, DomainError>` containing locations where the symbol is defined or used.
- **generate_repo_map**: Returns `Result<String, DomainError>` containing a generated map representation of the repository structure.
- **is_indexed**: Returns `bool` indicating whether the codebase has been fully processed by the indexer.

**Example:**
```rs
// Usage within an async context
let indexer = get_indexer_instance().await;

if !indexer.is_indexed() {
    indexer.index_codebase().await?;
}

let results = indexer.search_symbol("create_database").await?;
println!("Found {} references", results.len());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [StorageRepo](StorageRepo.md)
- [HealthLogRepo](HealthLogRepo.md)
<!-- OMEN:SEE_ALSO:END -->
