## CrateSummaryModule

**Syntax:**
```rs
pub struct CrateSummaryModule {
    module_path: String,
    summary_path: std::path::PathBuf,
    summary_role: String,
}
```

**Description:**
Represents a specific module within a crate being processed for documentation generation. It stores the path to the source file, the destination path for its generated summary, and the context role of that summary.

**Parameters:**
- `module_path` — The string identifier or filesystem path locating the Rust module within the crate.
- `summary_path` — The target `PathBuf` where the documentation summary artifact will be written.
- `summary_role` — A string defining the semantic role (e.g., "core", "utility") assigned to this specific summary block.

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
