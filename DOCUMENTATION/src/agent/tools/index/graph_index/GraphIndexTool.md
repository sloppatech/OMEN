## GraphIndexTool

**Syntax:**
```rs
pub struct GraphIndexTool;
```

**Description:**
A zero-sized marker type representing the `GraphIndex` tool within the agent's tool registry. It serves as a container for metadata or configuration specific to graph indexing operations, though it currently holds no data fields.

**Parameters:**
None.

**Returns:**
N/A (This is a struct definition).

**Example:**
```rs
// Instantiation typically occurs implicitly by the agent runtime.
let tool = GraphIndexTool; 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_test_tags](rust_test_tags.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
