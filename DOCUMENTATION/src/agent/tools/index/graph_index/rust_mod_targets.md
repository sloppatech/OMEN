## rust_mod_targets

**Syntax:**
```rs
fn rust_mod_targets(content: &str) -> Vec<String>
```

**Description:**
Parses Rust source code to extract and return a sorted, unique list of module identifiers found within the file. It utilizes the Tree-sitter parser to identify `mod_item` nodes and extracts their names.

**Parameters:**
- `content` — The Rust source code string to be analyzed for module declarations.

**Returns:**
A vector of strings containing the extracted module names, sorted alphabetically with duplicates removed. Returns an empty vector if parsing fails or no modules are found.

**Example:**
```rs
// Given content: "mod foo; mod bar;"
let targets = rust_mod_targets("mod foo; mod bar;");
// Result: ["bar", "foo"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GraphIndexTool](GraphIndexTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_test_tags](rust_test_tags.md)
- [resolve_rust_mod](resolve_rust_mod.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
