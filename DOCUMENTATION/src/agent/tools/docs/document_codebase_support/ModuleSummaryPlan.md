## ModuleSummaryPlan

**Syntax:**
```rs
struct ModuleSummaryPlan {
    module_path: String,
    summary_dir: std::path::PathBuf,
    summary_path: std::path::PathBuf,
    state_path: std::path::PathBuf,
    source_files: Vec<String>,
    dependencies: Vec<String>,
    symbols: Vec<ModuleSymbolDoc>,
    input_hashes: std::collections::BTreeMap<String, String>,
}
```

**Description:**
Represents a structured plan for generating documentation summaries for a specific code module. It aggregates file paths, dependency lists, symbol data, and checksums required to orchestrate the documentation process.

**Parameters:**
- `module_path` — The absolute path string identifying the root directory of the target module.
- `summary_dir` — The output directory where generated summary files will be stored.
- `summary_path` — The specific file path for the main summary document within the summary directory.
- `state_path` — A designated file path used to store the current processing state or cache data.
- `source_files` — A list of source file paths (relative or absolute) included in this module's scope.
- `dependencies` — A vector of string identifiers representing external modules or libraries required by this unit.
- `symbols` — A collection of documented symbols extracted from the source files for inclusion in the summary.
- `input_hashes` — A map associating input file names with their content hashes to detect changes and invalidate stale caches.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModuleSymbolDoc](ModuleSymbolDoc.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
