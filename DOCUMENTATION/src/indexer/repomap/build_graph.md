## build_graph

**Syntax:**
```rs
fn build_graph(
    &self,
    defines: &HashMap<String, HashSet<String>>,
    references: &HashMap<String, Vec<String>>,
    mentioned_idents: &HashSet<String>,
    chat_files: &HashSet<String>,
) -> HashMap<String, HashMap<String, f64>>;
```

**Description:**
Constructs a weighted dependency graph between source files based on identifier definitions and references. The algorithm prioritizes connections involving identifiers currently relevant to the context or files within the active session, applying multipliers for significance and ambiguity.

**Parameters:**
- `defines` — Maps each identifier to the set of files where it is defined.
- `references` — Maps each identifier to the list of files that reference it.
- `mentioned_idents` — Set of identifiers currently relevant (e.g., in chat context) for boosting weights.
- `chat_files` — Set of source files involved in the current session, used to boost connection weights.

**Returns:**
A nested HashMap representing a weighted directed graph where keys are source file paths and values map target file paths to connection strength scores (`f64`).

**Example:**
```rs
// Assuming 'repo' implements the method interface:
let connections = repo.build_graph(&defines, &references, &relevant_ids, &session_files);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [is_meaningful_name](is_meaningful_name.md)
- [Tag](Tag.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
<!-- OMEN:SEE_ALSO:END -->
