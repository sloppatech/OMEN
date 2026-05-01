## parse_crate_narrative

**Syntax:**
```rs
fn parse_crate_narrative(text: &str, modules: &[CrateSummaryModule]) -> (String, String, String)
```

**Description:**
Parses a crate's narrative text to extract the Purpose, Architecture, and Entry Points sections. If specific sections are missing or empty in the input text, it falls back to generating default content based on the provided module summary.

**Parameters:**
- `text` — The raw markdown string containing the potential narrative sections (Purpose, Architecture, Entry Points).
- `modules` — A slice of `CrateSummaryModule` used to generate fallback content when input sections are missing or empty.

**Returns:**
A tuple containing three strings in order: 
1. The extracted or default Purpose description.
2. The extracted or default Architecture description.
3. The extracted or default Entry Points description.

**Example:**
```rs
let modules = /* ... */;
let (purpose, architecture, entry_points) = parse_crate_narrative(raw_text, &modules);
// Returns (default_purpose, "Architecture is modular", "main.rs") if text lacks Purpose and Architecture sections.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [collapse_ws](collapse_ws.md)
- [extract_markdown_section](extract_markdown_section.md)
- [CrateSummaryModule](CrateSummaryModule.md)
- [default_crate_purpose](default_crate_purpose.md)
- [default_crate_architecture](default_crate_architecture.md)
- [default_crate_entry_points](default_crate_entry_points.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
<!-- OMEN:SEE_ALSO:END -->
