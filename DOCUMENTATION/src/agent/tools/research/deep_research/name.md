## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Returns the unique identifier string for this research tool instance.

**Returns:**
The constant literal `"deep_research"`.

**Example:**
```rs
let id = deep_tool.name();
// id == "deep_research"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [do_llm_complete](do_llm_complete.md)
- [research_llm_complete](research_llm_complete.md)
- [generate_sub_queries](generate_sub_queries.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
