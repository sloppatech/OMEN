## default_system_prompt

**Syntax:**
```rs
fn default_system_prompt() -> &'static str
```

**Description:**
Returns a static string containing the core instructions and behavioral guidelines for the OMEN AI coding agent. This prompt defines principles for context efficiency, loop prevention, data integrity, and task completion.

**Parameters:**
None

**Returns:**
A `&'static str` representing the system instruction set used to initialize the AI's operational mode.

**Example:**
```rs
fn main() {
    let instructions = default_system_prompt();
    println!("{}", instructions);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [main](main.md)
- [init_sqlite_storage](init_sqlite_storage.md)
- [seed_config_if_missing](seed_config_if_missing.md)
- [seed_themes_if_missing](seed_themes_if_missing.md)
- [seed_snippets_if_missing](seed_snippets_if_missing.md)
- [default_document_module_snippet](default_document_module_snippet.md)
- [seed_system_prompt_if_missing](seed_system_prompt_if_missing.md)
<!-- OMEN:SEE_ALSO:END -->
