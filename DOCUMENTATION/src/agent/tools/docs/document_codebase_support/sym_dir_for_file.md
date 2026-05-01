## sym_dir_for_file

**Syntax:**
```rs
fn sym_dir_for_file(
    doc_root: &std::path::Path,
    root: &std::path::Path,
    file_path: &std::path::Path,
) -> std::path::PathBuf;
```

**Description:**
Calculates the target documentation directory path for a given source file by resolving its relative location within a project root. It constructs a path joining the documentation root with the file's relative directory and filename stem.

**Parameters:**
- `doc_root` — The base directory where generated documentation files are stored.
- `root` — The project root path used to determine the relative location of the source file.
- `file_path` — The absolute or relative path to the source file being processed.

**Returns:**
A `PathBuf` representing the calculated destination directory for the documentation output corresponding to the input file.

**Example:**
```rs
// Given doc_root="/docs", root="/src", and file_path="/src/utils/helpers.rs"
let result = sym_dir_for_file(doc_root, root, file_path);
// Result: "/docs/utils/helpers" (assuming stem is "helpers")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
- [build_document_user_msg](build_document_user_msg.md)
<!-- OMEN:SEE_ALSO:END -->
