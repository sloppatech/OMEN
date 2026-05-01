## FileWork

**Syntax:**
```rs
struct FileWork {
    file_path: PathBuf,
    content: Arc<String>,
    relative: PathBuf,
    ext: String,
    sym_dir: PathBuf,
    state_path: PathBuf,
    completed: BTreeSet<String>,
    pending: Vec<crate::indexer::Tag>,
    all_tags: Vec<crate::indexer::Tag>,
    stable_names: std::collections::BTreeMap<(String, usize), String>,
}
```

**Description:**
Represents the working state and metadata for a single file during codebase indexing operations. It aggregates path information, content ownership, tracking sets for processed tags, and name resolution data required by the indexer.

**Parameters:**
- `file_path` — Absolute path to the source file being processed.
- `content` — Arc-wrapped string containing the full text content of the file.
- `relative` — Path relative to the workspace root used for indexing context.
- `ext` — File extension string derived from the filename.
- `sym_dir` — Path to the directory containing symbol files or related metadata.
- `state_path` — Path used to store intermediate state or checkpoint data for this file.
- `completed` — Set of identifiers (e.g., function names) that have already been fully processed.
- `pending` — Vector of tags awaiting processing in the current indexing pass.
- `all_tags` — Vector containing all detected tags associated with the file.
- `stable_names` — Map storing stable name resolutions keyed by a tuple of original name and an index.

**Example:**
```rs
let work = FileWork {
    file_path: PathBuf::from("src/main.rs"),
    content: Arc::new(String::from("// code")),
    relative: PathBuf::from("main.rs"),
    ext: "rs".to_string(),
    sym_dir: PathBuf::from("./sym"),
    state_path: PathBuf::from("./state/main.rs"),
    completed: BTreeSet::new(),
    pending: vec![],
    all_tags: vec![],
    stable_names: std::collections::BTreeMap::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocumentCodebaseTool](DocumentCodebaseTool.md)
- [SeeAlsoMode](SeeAlsoMode.md)
- [parse_see_also_mode](parse_see_also_mode.md)
- [DocCuration](DocCuration.md)
- [CuratedSymbol](CuratedSymbol.md)
- [CuratedRef](CuratedRef.md)
- [SymbolKey](SymbolKey.md)
- [SeeAlsoTarget](SeeAlsoTarget.md)
<!-- OMEN:SEE_ALSO:END -->
