## load_module_summary_index

**Syntax:**
```rs
fn load_module_summary_index(
    root: &std::path::Path,
) -> std::collections::BTreeMap<String, String>
```

**Description:**
Scans the documentation directory rooted at `root` for files named `_module_summary.md`, extracts their summaries, and returns them as a key-value map.

**Parameters:**
- `root` — The root path where the documentation structure is located.

**Returns:**
A map where keys are module directory paths relative to the documentation root and values are extracted text summaries; an empty map if no documentation exists.

**Example:**
```rs
let index = load_module_summary_index(&project_root);
for (module, summary) in &index {
    println!("{}: {}", module, summary);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [first_sentence](first_sentence.md)
- [extract_markdown_section](extract_markdown_section.md)
- [default_documentation_root](default_documentation_root.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
<!-- OMEN:SEE_ALSO:END -->
