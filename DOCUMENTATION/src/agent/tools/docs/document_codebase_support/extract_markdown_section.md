## extract_markdown_section

**Syntax:**
```rs
fn extract_markdown_section(markdown: &str, heading: &str) -> Option<String>
```

**Description:**
Extracts the text content belonging to a specific Markdown section identified by its two-level header. Returns `Some(text)` containing the section's body if found, or `None` if the section is missing or empty.

**Parameters:**
- `markdown` — The full Markdown document string to search within.
- `heading` — The title of the section (without the "## " prefix) to locate.

**Returns:**
The trimmed content lines between the target heading and the next level-one or level-two header, or `None`.

**Example:**
```rs
let doc = "## Introduction\nThis is intro text.\n## Conclusion";
if let Some(content) = extract_markdown_section(doc, "Introduction") {
    // content == "This is intro text."
}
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
