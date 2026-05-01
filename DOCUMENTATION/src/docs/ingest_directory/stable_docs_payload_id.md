## stable_docs_payload_id

**Syntax:**
```rs
fn stable_docs_payload_id(scope: &str, krate: &str, rel_path: &str, chunk_idx: usize) -> String;
```

**Description:**
Generates a unique identifier string for documentation chunks by combining the crate scope, name, relative path, and chunk index. This formatted ID ensures deterministic identification of specific content segments within a documentation set.

**Parameters:**
- `scope` — The namespace or scope context of the item being documented.
- `krate` — The name of the Rust crate containing the documentation.
- `rel_path` — The relative file path to the source code generating the documentation.
- `chunk_idx` — The zero-based index identifying a specific chunk within that document.

**Returns:**
A formatted string in the pattern `"docs:{scope}:{krate}:{rel_path}:{chunk_idx}"`.

**Example:**
```rs
let id = stable_docs_payload_id("my_module", "serde_json", "src/lib.rs", 0);
// Result: "docs:my_module:serde_json:src/lib.rs:0"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
<!-- OMEN:SEE_ALSO:END -->
