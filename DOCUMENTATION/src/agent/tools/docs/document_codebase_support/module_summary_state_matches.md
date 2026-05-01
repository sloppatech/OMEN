## module_summary_state_matches

**Syntax:**
```rs
fn module_summary_state_matches(
    state_path: &std::path::Path,
    summary_path: &std::path::Path,
    input_hashes: &std::collections::BTreeMap<String, String>,
) -> bool
```

**Description:**
Verifies that the JSON file at `state_path` contains an `input_hashes` object matching the provided `input_hashes` map exactly. Returns false if files are missing, unreadable, or contain invalid data.

**Parameters:**
- `state_path` — Path to the state JSON file containing stored input hashes.
- `summary_path` — Path to the summary file (existence is checked but content ignored).
- `input_hashes` — The current map of input file names to their expected hash values for comparison.

**Returns:**
`true` if both files exist, the state file contains valid JSON with an `input_hashes` object that matches the count and key-value pairs of `input_hashes`; otherwise `false`.

**Example:**
```rs
let current_hashes = std::collections::BTreeMap::new();
current_hashes.insert("file_a.txt".to_string(), "abc123".to_string());

if module_summary_state_matches(
    &PathBuf::from("/path/to/state.json"),
    &PathBuf::from("/path/to/summary.json"),
    &current_hashes,
) {
    println!("State matches current input hashes.");
} else {
    println!("State mismatch or files missing.");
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
