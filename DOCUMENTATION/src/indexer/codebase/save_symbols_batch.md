## save_symbols_batch

**Syntax:**
```rs
pub async fn save_symbols_batch(&self, tx: &tokio_postgres::Transaction<'_>, path: &str, cache_key: &str, symbols: &[crate::indexer::Tag]) -> Result<()>
```

**Description:**
Asynchronously inserts a batch of symbol definitions into the `code_symbols` table within the specified database schema. It skips execution if the input slice is empty to optimize performance.

**Parameters:**
- `tx` — The active PostgreSQL transaction used for executing the insert statement.
- `path` — The source file path associated with the symbols being inserted.
- `cache_key` — A unique identifier used to track cache validity for this batch of data.
- `symbols` — A slice of `Tag` objects containing symbol metadata such as name, kind, line numbers, and signature.

**Returns:**
Result indicating success or failure of the database operation; returns `Ok(())` immediately if no symbols are provided.

**Example:**
```rs
// Insert a batch of symbols into the index
let mut symbols = vec![Tag { name: "main", kind: 1, line: 5, end_line: 10, signature: "void main()" }];
codebase.save_symbols_batch(&tx, "/src/main.rs", "cache_v1", &symbols).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PathAndCacheKey](PathAndCacheKey.md)
- [RefreshIndexResults](RefreshIndexResults.md)
- [IndexState](IndexState.md)
- [load](load.md)
- [compute_diff](compute_diff.md)
- [compute_cache_key](compute_cache_key.md)
- [CodebaseIndexer](CodebaseIndexer.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
