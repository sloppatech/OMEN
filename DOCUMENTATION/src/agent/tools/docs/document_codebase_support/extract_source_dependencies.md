## extract_source_dependencies

**Syntax:**
```rs
fn extract_source_dependencies(file_path: &std::path::Path, content: &str) -> std::collections::BTreeSet<String>
```

**Description:**
Determines the type of source file based on its extension and delegates to a specific parser (Rust or C-family) to extract dependency statements. Returns an empty set for unsupported file types.

**Parameters:**
- `file_path` — The path to the source file, used to determine the language via its extension.
- `content` — The raw string content of the file to be parsed for dependencies.

**Returns:**
A sorted collection (`BTreeSet<String>`) of extracted dependency identifiers or an empty set if no dependencies are found or the file type is unsupported.

**Example:**
```rs
// Extracts "serde", "tokio" from a Rust file, or "stdio.h" from a C file
let deps = extract_source_dependencies(&Path::new("main.rs"), &rust_content); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_rust_use_dependencies](extract_rust_use_dependencies.md)
- [extract_c_family_dependencies](extract_c_family_dependencies.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
<!-- OMEN:SEE_ALSO:END -->
