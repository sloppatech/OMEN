## Tag

**Syntax:**
```rs
pub struct Tag {
    pub rel_fname: String,
    pub fname: String,
    pub line: usize,
    pub name: String,
    pub kind: String,
}
```

**Description:**
Represents a code element (such as a function or variable) found during indexing, containing its location and classification details.

**Parameters:**
- `rel_fname` — The relative file path where the symbol is defined.
- `fname` — The absolute or full file name of the source.
- `line` — The 0-based line number in the source file where the symbol starts.
- `name` — The identifier name of the symbol (e.g., function name, variable name).
- `kind` — A string categorizing the symbol type (e.g., "function", "class", "variable").

**Returns:**
None (Structure definition only).

**Example:**
```rs
// Usage in Rust code to create a new Tag instance
let my_tag = Tag {
    rel_fname: "src/main.rs".to_string(),
    fname: "/project/src/main.rs".to_string(),
    line: 42,
    name: "process_data".to_string(),
    kind: "function".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [new](new.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
- [build_references](build_references.md)
<!-- OMEN:SEE_ALSO:END -->
