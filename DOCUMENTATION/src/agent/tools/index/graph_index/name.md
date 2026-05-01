## name

**Syntax:**
```rust
fn name(&self) -> &str
```

**Description:**
Returns the identifier string for this tool, which is used to distinguish it within the graph index system.

**Example:**
```rust
let tool_name = graph_index.name();
// Result: "graph_index"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GraphIndexTool](GraphIndexTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_test_tags](rust_test_tags.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
