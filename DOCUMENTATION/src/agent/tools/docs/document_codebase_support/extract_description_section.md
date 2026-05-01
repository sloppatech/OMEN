## extract_description_section

Extracts the description content from a structured documentation block.

**Syntax:**
```rs
fn extract_description_section(doc_text: &str) -> Option<String>
```

**Description:**
Parses the input string to locate and extract text following the `**Description:**` marker, stopping at the next bold header or code fence. Returns the extracted content with collapsed whitespace as an `Option<String>`.

**Parameters:**
- `doc_text` — The full documentation text containing the description section to parse.

**Returns:**
The cleaned description text if found and non-empty; otherwise `None`.

**Example:**
```rs
// Given doc_text:
// **Description:** This function parses input.
//
// **Parameters:** ...
// extract_description_section(doc_text) -> Some("This function parses input.")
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
