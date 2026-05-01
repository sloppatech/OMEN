## default_selfmod_workflow_snippet

**Syntax:**
```rs
fn default_selfmod_workflow_snippet() -> &'static str
```

**Description:**
Returns a predefined YAML-formatted workflow string used to guide the selfmod loop through indexed search, targeted inspection, and atomic code changes.

**Returns:**
A static string slice containing the structured instructions for the `selfmod-workflow`.

**Example:**
```rs
let workflow_template = default_selfmod_workflow_snippet();
println!("{}", workflow_template);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [collect_input_key_burst](collect_input_key_burst.md)
- [append_debug_log](append_debug_log.md)
- [process_terminal_event](process_terminal_event.md)
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [default_system_prompt](default_system_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
