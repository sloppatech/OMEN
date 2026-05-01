## stable_name_for_tag

**Syntax:**
```rs
fn stable_name_for_tag(
    stable_names: &std::collections::BTreeMap<(String, usize), String>,
    tag: &crate::indexer::Tag,
) -> String
```

**Description:**
Retrieves a canonical identifier name for a given code tag from the provided map. If no mapping exists, it returns the original tag name as a fallback.

**Parameters:**
- `stable_names` — A sorted map of stable identifiers keyed by tag name and line number.
- `tag` — The source tag object containing metadata used for lookup.

**Returns:**
The resolved stable identifier string, or the original tag name if not found in the map.

**Example:**
```rs
let result = stable_name_for_tag(&stable_names_map, &current_tag);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
- [build_document_user_msg](build_document_user_msg.md)
<!-- OMEN:SEE_ALSO:END -->
