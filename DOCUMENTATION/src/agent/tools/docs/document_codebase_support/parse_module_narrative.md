## parse_module_narrative

**Syntax:**
```rs
fn parse_module_narrative(text: &str, plan: &ModuleSummaryPlan) -> (String, String, String);
```

**Description:**
Extracts and normalizes the "Purpose", "Architecture", and "Entry Points" sections from a module's text description. It returns default values for any missing or empty sections based on the provided `ModuleSummaryPlan`.

**Parameters:**
- `text` — The raw source string containing the module documentation.
- `plan` — A reference to a `ModuleSummaryPlan` used to generate fallback content when specific sections are absent.

**Returns:**
A tuple of three strings: `(purpose, architecture, entry_points)` representing the normalized content for each section.

**Example:**
```rs
// Extracts narrative from existing documentation or generates defaults
let (p, a, e) = parse_module_narrative(raw_doc_text, &summary_plan);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModuleSummaryPlan](ModuleSummaryPlan.md)
- [collapse_ws](collapse_ws.md)
- [extract_markdown_section](extract_markdown_section.md)
- [default_module_purpose](default_module_purpose.md)
- [default_module_architecture](default_module_architecture.md)
- [default_module_entry_points](default_module_entry_points.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
<!-- OMEN:SEE_ALSO:END -->
