## build_crate_summary_prompt

**Syntax:**
```rs
fn build_crate_summary_prompt(modules: &[CrateSummaryModule]) -> Vec<crate::llm::Message>
```

**Description:**
Constructs a prompt message sequence for an LLM to generate concise crate-level orientation notes based on provided module summaries. It includes a system instruction enforcing specific Markdown sections and a user message containing the formatted module inventory.

**Parameters:**
- `modules` — A slice of `CrateSummaryModule` structs containing the path and summary role for each documented module.

**Returns:**
A vector of LLM messages configured as "system" and "user" roles to guide the documentation generation process.

**Example:**
```rs
// minimal usage example
let modules = vec![crate::CrateSummaryModule {
    module_path: String::from("core"),
    summary_role: String::from("Core logic")
}];
let messages = build_crate_summary_prompt(&modules);
// Returns a Vec containing system and user message structs.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CrateSummaryModule](CrateSummaryModule.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
