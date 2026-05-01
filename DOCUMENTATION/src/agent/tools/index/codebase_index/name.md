## name

**Syntax:**
```rs
fn name(&self) -> &str { "codebase_index" }
```

**Description:**
Returns the unique identifier string associated with this codebase index tool instance.

**Returns:**
A reference to the static string literal `"codebase_index"`.

**Example:**
```rs
let idx = CodebaseIndex::new();
if idx.name() == "codebase_index" { /* ... */ }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseIndexTool](CodebaseIndexTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
