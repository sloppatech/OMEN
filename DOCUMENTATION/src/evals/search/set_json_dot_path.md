## set_json_dot_path

**Syntax:**
```rs
fn set_json_dot_path(
    root: &mut serde_json::Value,
    key: &str,
    value: serde_json::Value,
) -> Result<()>
```

**Description:**
Updates an existing value within a JSON structure using a dot-delimited path string. The function traverses the hierarchy and replaces the value at the final specified key, provided the path and key already exist.

**Parameters:**
- `root` — A mutable reference to the `serde_json::Value` acting as the JSON root.
- `key` — A dot-separated string representing the path to the target field (e.g., `"user.profile.name"`).
- `value` — The new `serde_json::Value` to be assigned to the target key.

**Returns:**
An empty `Result<()>` on success, or an error if the path is invalid, contains empty segments, or refers to non-existent keys/objects.

**Example:**
```rs
let mut data = serde_json::json!({
    "settings": {
        "theme": "light"
    }
});

set_json_dot_path(&mut data, "settings.theme", serde_json::json!("dark")).unwrap();

// data is now {"settings": {"theme": "dark"}}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_config_overrides](apply_config_overrides.md)
- [parse_variants_file](parse_variants_file.md)
- [run_variant_search](run_variant_search.md)
- [run_suite_search](run_suite_search.md)
<!-- OMEN:SEE_ALSO:END -->
