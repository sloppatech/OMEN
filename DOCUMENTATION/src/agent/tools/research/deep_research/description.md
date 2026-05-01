## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns the textual description of this tool, detailing its function to conduct deep research via a GPT-researcher-style orchestration loop. This process involves generating sub-queries, parallel web searches, reading top sources, and synthesizing a final report.

**Parameters:**
None (Instance method).

**Example:**
```rs
let tool = DeepResearchTool::new();
let help_text: &str = tool.description();
// Output: "Conduct deep research on a topic using a gpt-researcher-style orchestration loop..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [do_llm_complete](do_llm_complete.md)
- [research_llm_complete](research_llm_complete.md)
- [generate_sub_queries](generate_sub_queries.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
