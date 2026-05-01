## stable_symbol_names_for_file

**Syntax:**
```rs
fn stable_symbol_names_for_file(
    tags: &[crate::indexer::Tag],
) -> std::collections::BTreeMap<(String, usize), String>
```

**Description:**
Generates unique, human-readable symbol names for a collection of code tags by appending numeric suffixes to resolve naming collisions. It maps each tag's original name and line number to its assigned stable identifier.

**Parameters:**
- `tags` — A slice of `Tag` structs containing the source symbols to process (name, line, kind).

**Returns:**
A sorted map where keys are tuples of `(original_name, line_number)` and values are the generated unique identifiers.

**Example:**
```rs
// Input: Two functions named "init" at lines 10 and 25
// Output: {("init", 10): "init", ("init", 25): "init_2"}
let result = stable_symbol_names_for_file(&tags);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
- [build_document_user_msg](build_document_user_msg.md)
<!-- OMEN:SEE_ALSO:END -->
