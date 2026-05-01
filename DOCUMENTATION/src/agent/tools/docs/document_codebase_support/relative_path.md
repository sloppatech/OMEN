## src/agent/tools/docs/document_codebase_support.rs:79–98

**Syntax:**
```rs
fn relative_path(from_dir: &std::path::Path, to_path: &std::path::Path) -> std::path::PathBuf
```

**Description:**
Computes the relative path from `from_dir` to `to_path`. If the paths share a common prefix, it traverses up that many levels using ".." and then appends the remaining segments of the destination. Returns "." if both paths are identical or point to the same directory.

**Parameters:**
- `from_dir` — The source directory path as a reference.
- `to_path` — The target file or directory path as a reference.

**Returns:**
A `PathBuf` representing the relative path from `from_dir` to `to_path`. If the paths are identical, it returns ".".

**Example:**
```rs
let base = Path::new("/home/user/project");
let target = Path::new("/home/user/docs/readme.md");
let rel = relative_path(base, target); // Results in "docs/readme.md"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
- [build_document_user_msg](build_document_user_msg.md)
<!-- OMEN:SEE_ALSO:END -->
