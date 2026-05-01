## render_crate_key_modules_table

**Syntax:**
```rs
fn render_crate_key_modules_table(
    modules: &[CrateSummaryModule],
    doc_root: &std::path::Path,
) -> String;
```

**Description:**
Generates a Markdown-formatted table summarizing the key modules of a crate. It iterates through the provided module list to construct rows containing relative links and their assigned roles.

**Parameters:**
- `modules` — A slice of `CrateSummaryModule` structs containing module path, summary path, and role data.
- `doc_root` — The root directory path used as a base for calculating relative links within the documentation structure.

**Returns:**
A string containing the complete Markdown table with headers ("Module", "Role") and populated rows.

**Example:**
```rs
let modules = vec![/* ... */];
let root = std::path::Path::new("/docs");
let markdown_table = render_crate_key_modules_table(&modules, root);
// Output: "| Module | Role |\n|--------|------|\n| [`main`](../src/main.rs) | Entry point |\n..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [relative_path](relative_path.md)
- [escape_md_table](escape_md_table.md)
- [CrateSummaryModule](CrateSummaryModule.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
<!-- OMEN:SEE_ALSO:END -->
