## ModuleSummaryGenerationReport

**Syntax:**
```rs
struct ModuleSummaryGenerationReport {
    generated_modules: usize,
    skipped_modules: usize,
    generated_crate_summary: bool,
    skipped_crate_summary: bool,
    errors: usize,
}
```

**Description:**
Aggregates statistics regarding the outcome of a module summary generation process, including counts of processed items and flags for crate summary status.

**Example:**
```rs
let report = ModuleSummaryGenerationReport {
    generated_modules: 12,
    skipped_modules: 3,
    generated_crate_summary: true,
    skipped_crate_summary: false,
    errors: 0,
};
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
