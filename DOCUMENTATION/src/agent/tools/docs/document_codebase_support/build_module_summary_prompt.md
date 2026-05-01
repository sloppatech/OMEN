## build_module_summary_prompt

**Syntax:**
```rs
fn build_module_summary_plan(plan: &ModuleSummaryPlan) -> Vec<crate::llm::Message>
```

**Description:**
Constructs a structured prompt for an LLM to generate concise module orientation notes. It formats the provided plan data into system and user messages that enforce specific output constraints and content sources.

**Parameters:**
- `plan` — A reference to a `ModuleSummaryPlan` containing the module path, source files, symbol inventory, and dependencies required for documentation generation.

**Returns:**
A vector of LLM messages (`Vec<crate::llm::Message>`) configured with system instructions defining the output format (Purpose, Architecture, Entry Points) and user data containing the context to be documented.

**Example:**
```rs
let plan = ModuleSummaryPlan {
    module_path: "src/agent/tools".to_string(),
    source_files: vec!["main.rs", "helper.rs"],
    symbols: vec![/* ... */],
    dependencies: vec![],
};

let messages: Vec<crate::llm::Message> = build_module_summary_prompt(&plan);
// The resulting 'messages' vector contains the system instruction and the populated user prompt.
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
