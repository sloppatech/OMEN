## write_summary_state

**Syntax:**
```rs
fn write_summary_state(
    state_path: &Path,
    input_hashes: &BTreeMap<String, String>,
) -> Result<()>;
```

**Description:**
Serializes the provided `input_hashes` and current timestamp into a JSON object and writes it to the specified file path. This function is used to persist the agent's state for documentation support.

**Parameters:**
- `state_path` — The filesystem path where the state JSON file will be written.
- `input_hashes` — A map containing string keys and values representing input hashes to be recorded in the state.

**Returns:**
A result indicating success or failure of the write operation.

**Example:**
```rs
let mut hashes = BTreeMap::new();
hashes.insert("file1.txt".to_string(), "a1b2c3d4".to_string());
write_summary_state(&Path::new("/tmp/agent_state.json"), &hashes)?;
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
