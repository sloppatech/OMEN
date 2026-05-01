## collect_module_summary_plans

**Syntax:**
```rs
fn collect_module_summary_plans(
    root: &std::path::Path,
    doc_root: &std::path::Path,
    file_symbols: &[(std::path::PathBuf, Vec<crate::indexer::Tag>)],
) -> Vec<ModuleSummaryPlan>
```

**Description:**
Aggregates parsed symbols and source files from the project root into `ModuleSummaryPlan` structures grouped by module directory. It enriches these plans with existing documentation content (summaries and hashes) where available and extracts file dependencies before returning a sorted list of non-empty plans.

**Parameters:**
- `root` — The base path containing the source code files to be indexed.
- `doc_root` — The target directory where generated documentation and summary metadata will reside.
- `file_symbols` — A slice of tuples pairing source file paths with their associated parser tags (symbols).

**Returns:**
A vector of `ModuleSummaryPlan` objects, sorted by module path, containing aggregated source files, dependencies, symbols, and document hashes for modules that have at least one symbol.

**Example:**
```rs
// Usage within a documentation pipeline to generate summaries
let plans = collect_module_summary_plans(&src_root, &doc_root, &indexed_symbols);
for plan in plans {
    println!("Processing module: {}", plan.module_path);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [ModuleSymbolDoc](ModuleSymbolDoc.md)
- [ModuleSummaryPlan](ModuleSummaryPlan.md)
- [extract_symbol_doc_summary](extract_symbol_doc_summary.md)
<!-- OMEN:SEE_ALSO:END -->
