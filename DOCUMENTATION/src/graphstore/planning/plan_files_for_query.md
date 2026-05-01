## plan_files_for_query

**Syntax:**
```rs
pub async fn plan_files_for_query(
    store: &dyn GraphStore,
    query: &str,
    seed_files: &[String],
    max_files: usize,
) -> anyhow::Result<FilePlan>
```

**Description:**
Asynchronously generates a ranked list of source files relevant to a text query by combining user-provided seeds with symbol lookups and graph traversal. It scores files based on direct matches, token proximity, and module dependencies before returning the top results up to a specified limit.

**Parameters:**
- `store` — The `GraphStore` implementation used for querying symbols and retrieving file neighbors.
- `query` — The text query string to search; empty strings result in an empty plan with zero score.
- `seed_files` — A slice of known relevant file paths that receive a high initial boost (10,000 points).
- `max_files` — The maximum number of files to include in the final result; clamped between 1 and 60 internally.

**Returns:**
An `anyhow::Result<FilePlan>` containing an ordered list of file items, each with a path, calculated score, and a list of reasons for inclusion (e.g., "seed_file", "symbol_match").

**Example:**
```rs
let plan = plan_files_for_query(
    &graph_store,
    "calculate_hash",
    &[src_path.to_string()],
    10
).await?;
// Returns FilePlan with top 10 relevant files including src_path and related modules.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FilePlanItem](FilePlanItem.md)
- [FilePlan](FilePlan.md)
- [extract_query_tokens](extract_query_tokens.md)
<!-- OMEN:SEE_ALSO:END -->
