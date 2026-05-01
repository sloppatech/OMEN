## render_module_summary_markdown

**Syntax:**
```rs
fn render_module_summary_markdown(
    plan: &ModuleSummaryPlan,
    purpose: &str,
    architecture: &str,
    entry_points: &str,
) -> String;
```

**Description:**
Generates a structured Markdown summary for a specific code module by combining the provided metadata and internal rendering logic. It formats the module's path, purpose, architecture, components, dependencies, and entry points into a unified documentation string.

**Parameters:**
- `plan` — A reference to a `ModuleSummaryPlan` containing the module's structural data (path, components, dependencies).
- `purpose` — A string slice describing the primary goal or function of the module.
- `architecture` — A string slice detailing the architectural design and patterns used within the module.
- `entry_points` — A string slice listing the public interfaces or entry points exposed by the module.

**Returns:**
A formatted Markdown string containing headers (`# Module`, `## Purpose`, etc.) and the corresponding content derived from the parameters and internal helper calls.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModuleSummaryPlan](ModuleSummaryPlan.md)
- [render_module_components_table](render_module_components_table.md)
- [render_dependencies_section](render_dependencies_section.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
<!-- OMEN:SEE_ALSO:END -->
