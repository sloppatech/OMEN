## default_document_module_snippet

**Syntax:**
```rs
fn default_document_module_snippet() -> &'static str
```

**Description:**
Returns a standardized documentation template string that guides step-by-step module documentation using range reads and append_file operations while minimizing context usage.

**Parameters:**
None.

**Returns:**
A static string containing the documentation workflow instructions with 4 phases: index check, planning, symbol processing, and completion marking.

**Example:**
```rs
let template = default_document_module_snippet();
// Use template in documentation generation workflows
println!("{}", template);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [seed_system_prompt_if_missing](seed_system_prompt_if_missing.md)
<!-- OMEN:SEE_ALSO:END -->
