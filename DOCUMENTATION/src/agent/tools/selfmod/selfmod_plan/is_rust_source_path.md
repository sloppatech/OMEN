## is_rust_source_path

**Syntax:**
```rs
fn is_rust_source_path(path: &str) -> bool
```

**Description:**
Checks if the specified file path corresponds to a Rust source code file by validating its extension.

**Parameters:**
- `path` — The string slice representing the file path to evaluate.

**Returns:**
`true` if the path ends with `.rs`, otherwise `false`.

**Example:**
```rs
let is_source = is_rust_source_path("main.rs"); // true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlanTool](SelfModPlanTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [ChangeRecord](ChangeRecord.md)
<!-- OMEN:SEE_ALSO:END -->
