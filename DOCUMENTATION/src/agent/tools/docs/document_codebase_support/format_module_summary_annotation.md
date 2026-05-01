## format_module_summary_annotation

**Syntax:**
```rs
fn format_module_summary_annotation(module_key: &str, summary: &str) -> String;
```

**Description:**
Generates a formatted annotation string combining a module identifier with its summary description. This is used internally for documenting codebase structures.

**Parameters:**
- `module_key` — The unique key or name identifying the specific module.
- `summary` — A concise text description summarizing the module's purpose or content.

**Returns:**
A formatted string prefixed with `[module]`, containing the key and summary separated by an em dash (e.g., `[module] core — Initialization logic`).

**Example:**
```rs
let annotation = format_module_summary_annotation("network", "TCP connection handler");
// Returns: "[module] network — TCP connection handler"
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
