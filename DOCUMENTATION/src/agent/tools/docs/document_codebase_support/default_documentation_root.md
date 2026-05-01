## default_documentation_root

**Syntax:**
```rs
fn default_documentation_root(root: &std::path::Path) -> std::path::PathBuf
```

**Description:**
Determines the appropriate path for a documentation directory by checking a candidate within the specified root first, then falling back to the current working directory. If neither location exists, it returns the original root-based candidate path regardless of existence.

**Parameters:**
- `root` — The base directory path to check for a "DOCUMENTATION" subdirectory.

**Returns:**
A `PathBuf` representing the resolved documentation path (either from the root or current directory if they exist).

**Example:**
```rs
let doc_path = default_documentation_root(&std::path::Path::new("/project"));
// Returns "/project/DOCUMENTATION" if it exists, 
// otherwise checks cwd for "/cwd/DOCUMENTATION",
// finally returning "/project/DOCUMENTATION" as the default.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
