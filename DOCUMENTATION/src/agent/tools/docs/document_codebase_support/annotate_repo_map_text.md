## annotate_repo_map_text

**Syntax:**
```rs
fn annotate_repo_map_text(
    root: &std::path::Path,
    map: &str,
    summaries: &std::collections::BTreeMap<String, String>,
) -> String;
```

**Description:**
Enhances a repository text map by inserting module summary annotations next to relevant file paths. It skips empty lines, indentation markers, and non-file entries, ensuring each unique module appears only once in the output.

**Parameters:**
- `root` — The root directory path used to calculate relative paths for keys matching the summary map.
- `map` — A string containing the raw repository text map where file paths are listed (typically ending with a colon).
- `summaries` — A BTreeMap mapping module identifiers to their corresponding summary strings; used to fetch annotations.

**Returns:**
A new string containing the original lines interleaved with formatted annotation lines for matching modules.

**Example:**
```rs
let summaries = std::collections::BTreeMap::from([
    ("src/main.rs".to_string(), "Main entry point logic.".to_string()),
]);
let result = annotate_repo_map_text(
    &Path::new("/project"),
    "src/main.rs:\nREADME.md:",
    &summaries,
);
// Result includes the original lines plus an annotation line for src/main.rs
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [module_key_for_file](module_key_for_file.md)
- [format_module_summary_annotation](format_module_summary_annotation.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
<!-- OMEN:SEE_ALSO:END -->
