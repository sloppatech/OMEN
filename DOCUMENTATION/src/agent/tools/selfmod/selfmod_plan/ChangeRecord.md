## ChangeRecord

**Syntax:**
```rs
struct ChangeRecord {
            path: String,
            new_content: String,
            old_hash: String,
            diff: Option<String>,
        }
```

**Description:**
A data structure used to track modifications during self-modification planning, storing the target file's path, content versions, and hash identifiers.

**Example:**
```rs
let record = ChangeRecord {
    path: "src/main.rs".to_string(),
    new_content: String::from("new implementation"),
    old_hash: "a1b2c3".to_string(),
    diff: Some("@@ -1 +1 @@\n-old\n+new"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlanTool](SelfModPlanTool.md)
- [is_rust_source_path](is_rust_source_path.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
