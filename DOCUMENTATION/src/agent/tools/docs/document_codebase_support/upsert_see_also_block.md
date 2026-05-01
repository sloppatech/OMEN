## upsert_see_also_block

**Syntax:**
```rs
fn upsert_see_also_block(doc_text: &str, block: Option<&str>) -> String;
```

**Description:**
Replaces any existing "OMEN" see-also block markers in the documentation text with a new optional block. If no new block is provided, it removes the old markers and cleans up trailing whitespace.

**Parameters:**
- `doc_text` — The original documentation string to be modified.
- `block` — An optional string containing the content to insert between the start/end markers.

**Returns:**
The updated documentation string with the see-also block replaced or removed, ensuring proper newline formatting at the end.

**Example:**
```rs
let doc = "Some docs\n";
let result = upsert_see_also_block(doc, Some("New Link"));
// Result: "Some docs\n\nNew Link"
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
- [build_document_user_msg](build_document_user_msg.md)
<!-- OMEN:SEE_ALSO:END -->
