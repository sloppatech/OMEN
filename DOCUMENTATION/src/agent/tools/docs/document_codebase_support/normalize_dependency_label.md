## normalize_dependency_label

**Syntax:**
```rs
fn normalize_dependency_label(path: &str) -> String;
```

**Description:**
Normalizes a Rust dependency path by trimming whitespace, removing empty segments, and simplifying crate qualifiers. It ensures that paths starting with `crate`, `std`, or `tokio` are limited to the first two components joined by `::`.

**Parameters:**
- `path` — The original string representing a dependency path (e.g., `"  crate :: module :: item "`).

**Returns:**
A normalized `String` where unnecessary qualifiers and empty parts have been removed, or the trimmed original string if no valid parts remain.

**Example:**
```rs
// Input: "crate::utils::helpers" -> Output: "crate::utils"
// Input: "  tokio::fs::read  "   -> Output: "tokio::fs"
// Input: "core::fmt"             -> Output: "core" (first part only)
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
