## render_module_components_table

**Syntax:**
```rs
fn render_module_components_table(plan: &ModuleSummaryPlan) -> String;
```

**Description:**
Generates a Markdown-formatted table summarizing the components defined within a module, including their names, kinds, and roles. This function iterates over the symbols in the provided plan to construct the output string.

**Parameters:**
- `plan` — A reference to a `ModuleSummaryPlan` containing the directory summary and a list of symbol definitions to be rendered.

**Returns:**
A `String` containing the complete Markdown table text, starting with headers ("Name | Kind | Role") followed by rows for each symbol in the plan.

**Example:**
```rs
let plan = get_module_summary(); // Assume this returns a valid ModuleSummaryPlan
let markdown_table = render_module_components_table(&plan);
println!("{}", markdown_table);
// Output:
// | Name | Kind | Role |
// |------|------|------|
// | [`MyComponent`](path/to/component.rs) | `Class` | Main entry point |
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [relative_path](relative_path.md)
- [ModuleSummaryPlan](ModuleSummaryPlan.md)
- [escape_md_table](escape_md_table.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
<!-- OMEN:SEE_ALSO:END -->
