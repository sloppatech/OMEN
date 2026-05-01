## extract_first_non_heading_paragraph

**Syntax:**
```rs
fn extract_first_non_heading_paragraph(markdown: &str) -> Option<String>
```

**Description:**
Extracts the first paragraph of plain text from a markdown string, excluding code blocks, headers, lists, and tables. Returns None if no valid paragraph content is found.

**Parameters:**
- `markdown` — Input string containing markdown-formatted content to parse.

**Returns:**
The extracted paragraph text wrapped in Option; returns Some(content) with whitespace collapsed, or None if the input contains only formatting elements.

**Example:**
```rs
let result = extract_first_non_heading_paragraph("# Header\nFirst valid line.");
// Result: Some("First valid line.")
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
