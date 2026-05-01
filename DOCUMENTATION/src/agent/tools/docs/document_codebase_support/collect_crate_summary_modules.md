## collect_crate_summary_modules

**Syntax:**
```rs
fn collect_crate_summary_modules(
    doc_root: &std::path::Path,
    module_plans: &[ModuleSummaryPlan],
) -> (
    Vec<CrateSummaryModule>,
    std::collections::BTreeMap<String, String>,
)
```

**Description:**
Aggregates crate module summaries and computes content hashes for change detection. It iterates through plans, reads summary files, extracts role descriptions, and sorts the results by path while skipping invalid entries.

**Parameters:**
- `doc_root` — Root directory used to calculate relative paths for input documentation files.
- `module_plans` — Slice of configuration plans defining which modules to process and their summary file locations.

**Returns:**
A tuple containing a sorted vector of collected module summaries and a BTreeMap linking relative paths to computed content hashes.

**Example:**
```rs
let (modules, input_hashes) = collect_crate_summary_modules(&doc_root, &plans);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModuleSummaryPlan](ModuleSummaryPlan.md)
- [first_sentence](first_sentence.md)
- [extract_markdown_section](extract_markdown_section.md)
- [CrateSummaryModule](CrateSummaryModule.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
<!-- OMEN:SEE_ALSO:END -->
