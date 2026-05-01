## default_module_entry_points

**Syntax:**
```rs
fn default_module_entry_points(plan: &ModuleSummaryPlan) -> String;
```

**Description:**
Generates a summary string listing the primary documented entry points from a module summary plan, or provides a fallback message if no symbols are available.

**Parameters:**
- `plan` — A reference to the `ModuleSummaryPlan` containing the list of symbols to extract names from.

**Returns:**
A formatted string listing up to 6 symbol names wrapped in backticks, joined by commas; otherwise returns a default instruction to consult the Key Components table.

**Example:**
```rs
// Given plan.symbols contains ["init_system", "start_logger", "cleanup"]
let result = default_module_entry_points(&plan);
// Returns: `Primary documented entry points include \`init_system\`, \`start_logger\`, \`cleanup\`.`
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModuleSummaryPlan](ModuleSummaryPlan.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
