## extract_symbol_doc_summary

**Syntax:**
```rs
fn extract_symbol_doc_summary(doc_text: &str) -> String;
```

**Description:**
Extracts a concise summary from the provided documentation text by prioritizing the description section, falling back to the first non-heading paragraph if necessary. Returns "No summary available." if no suitable content is found.

**Parameters:**
- `doc_text` — The raw documentation string containing symbol information.

**Returns:**
A summarized string representing the symbol's primary description or a default message indicating unavailability.

**Example:**
```rs
let doc = r#"
## Description
This function calculates the total sum.

## Details
More details here...
"#;
let summary = extract_symbol_doc_summary(doc); 
// Result: "This function calculates the total sum."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_description_section](extract_description_section.md)
- [extract_first_non_heading_paragraph](extract_first_non_heading_paragraph.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
<!-- OMEN:SEE_ALSO:END -->
