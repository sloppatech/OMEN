## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a documentation string describing how the tool constructs a deterministic code graph of files, symbols, and edges. It details that the resulting GraphStore is persisted via a SQLite backend (in `omen.db`) or a configured Postgres schema.

**Parameters:**
- None

**Example:**
```rs
let desc = index.description();
// desc contains: "Build a deterministic code graph..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GraphIndexTool](GraphIndexTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_test_tags](rust_test_tags.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
