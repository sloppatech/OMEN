## escape_md_table

**Syntax:**
```rs
fn escape_md_table(text: &str) -> String
```

**Description:**
Sanitizes text for safe inclusion in Markdown tables by collapsing whitespace and escaping pipe characters to prevent table breaking.

**Parameters:**
- `text` — Input string slice containing content that may include delimiters or irregular spacing.

**Returns:**
A processed `String` where internal pipes are escaped (`\|`) and whitespace is normalized.

**Example:**
```rs
let safe_text = escape_md_table("Name | Age");
// Output ensures the pipe does not split the table cell incorrectly
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [collapse_ws](collapse_ws.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
