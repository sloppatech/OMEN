## schema

**Syntax:**
```rust
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON object defining the schema for graph indexing parameters, specifying expected properties and their types. The schema indicates that no arguments are strictly required to invoke the operation.

**Parameters:**
- None

**Returns:**
A `serde_json::Value` containing a structured definition where:
- `path` (string) defines the root directory to index (defaults to ".")
- `force` (boolean) enables re-indexing all files if true (defaults to false)
- `extensions` (array of strings) lists file extensions to include (defaults to ["rs","go","c","h"])

**Example:**
```rust
let value = index_tool.schema();
// Returns: {"type":"object","properties":{"path":{...},"force":{...},"extensions":{...}},"required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GraphIndexTool](GraphIndexTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [rust_test_tags](rust_test_tags.md)
- [rust_mod_targets](rust_mod_targets.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
