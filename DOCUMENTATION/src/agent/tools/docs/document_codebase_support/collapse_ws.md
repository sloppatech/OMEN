## collapse_ws

**Syntax:**
```rs
fn collapse_ws(text: &str) -> String
```

**Description:**
Normalizes whitespace within a string by collapsing multiple spaces, tabs, or newlines into single spaces and trimming leading or trailing whitespace.

**Parameters:**
- `text` — The input string to process.

**Returns:**
A new String containing the normalized text with single-space separation between words.

**Example:**
```rs
let s = collapse_ws("  hello   world\n");
// s == "hello world"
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
