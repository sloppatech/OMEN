## parse_md_link_entry

**Syntax:**
```rs
fn parse_md_link_entry(s: &str) -> Option<(String, String)>
```

**Description:**
Parses a Markdown-formatted list item link string into its label and destination URL components. The function expects the input to follow the `- [label](url)` pattern.

**Parameters:**
- `s` — The input string slice representing the Markdown link entry to be parsed.

**Returns:**
An `Option` containing a tuple of `(String, String)` representing the extracted label and URL if the format is valid; otherwise, `None`.

**Example:**
```rs
let entry = "- [Rust Language](https://www.rust-lang.org)";
let parsed = parse_md_link_entry(entry);
// Returns: Some(("Rust Language".to_string(), "https://www.rust-lang.org".to_string()))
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
