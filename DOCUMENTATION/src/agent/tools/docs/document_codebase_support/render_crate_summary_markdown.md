## render_crate_summary_markdown

**Syntax:**
```rs
fn render_crate_summary_markdown(
    doc_root: &std::path::Path,
    modules: &[CrateSummaryModule],
    purpose: &str,
    architecture: &str,
    entry_points: &str,
) -> String;
```

**Description:**
Generates a formatted Markdown string containing the crate summary with sections for purpose, architecture, key modules, and entry points. Trims whitespace from input strings before formatting to ensure clean output.

**Parameters:**
- `doc_root` — The root path of the documentation directory used to resolve module links or paths within the generated table.
- `modules` — A slice of `CrateSummaryModule` items representing the key modules to be listed in the summary.
- `purpose` — A string describing the primary purpose or goal of the crate.
- `architecture` — A string describing the architectural structure and design decisions of the crate.
- `entry_points` — A string detailing the main entry points or public API surface of the crate.

**Returns:**
A complete Markdown-formatted `String` containing the structured crate summary, ready for documentation generation.

**Example:**
```rs
// minimal usage example
let markdown_output = render_crate_summary_markdown(
    &Path::new("/docs/root"),
    modules_slice,
    "This crate provides efficient data processing",
    "Modular architecture with separate parsing and rendering layers",
    "main(), process_data()"
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CrateSummaryModule](CrateSummaryModule.md)
- [render_crate_key_modules_table](render_crate_key_modules_table.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
<!-- OMEN:SEE_ALSO:END -->
