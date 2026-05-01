## generate

**Syntax:**
```rs
pub async fn generate(
    &self,
    root: &Path,
    config: &RepoMapConfig,
    mentioned_idents: &HashSet<String>,
    chat_files: &HashSet<String>,
) -> Result<String>
```

**Description:**
Generates a ranked repository map string by analyzing code symbols and applying PageRank weighting to selected tags based on context relevance.

**Parameters:**
- `root` — The root directory path of the repository being indexed.
- `config` — Configuration settings determining token budget and mapping behavior.
- `mentioned_idents` — Set of identifiers currently referenced in the user query or context.
- `chat_files` — Set of file paths relevant to the current conversation session.

**Returns:**
A formatted string containing the selected repository map tags, or an error if processing fails.

**Example:**
```rs
let map = repo_map.generate(root, &config, &idents, &files).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapConfig](RepoMapConfig.md)
- [new](new.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
- [build_references](build_references.md)
- [build_graph](build_graph.md)
- [pagerank](pagerank.md)
- [rank_tags](rank_tags.md)
<!-- OMEN:SEE_ALSO:END -->
