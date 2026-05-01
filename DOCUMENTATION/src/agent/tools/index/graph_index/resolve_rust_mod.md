## resolve_rust_mod

**Syntax:**
```rs
fn resolve_rust_mod(
    root: &std::path::Path, 
    current_file: &std::path::Path, 
    mod_name: &str
) -> Option<String>
```

**Description:**
Locates the file path for a Rust module based on its name relative to the current file's directory. It supports both single-file modules (e.g., `mod_name.rs`) and folder-style modules (e.g., `mod_name/mod.rs`), returning the path relative to the specified root if found.

**Parameters:**
- `root` — The base directory used as the prefix for calculating relative paths.
- `current_file` — The absolute or relative path of the file currently being processed, from which the module search begins.
- `mod_name` — The name of the module to resolve (without extension).

**Returns:**
An `Option<String>` containing the relative path string if the module file is found; otherwise, returns `None`.

**Example:**
```rs
// Given root="/project/src", current_file="/project/src/main.rs", and mod_name="utils"
// If "/project/src/utils.rs" exists:
let result = resolve_rust_mod(&Path::new("/project/src"), &Path::new("/project/src/main.rs"), "utils");
// Result: Some("utils.rs")

// If only the folder structure exists ("/project/src/utils/mod.rs"):
let result = resolve_rust_mod(&Path::new("/project/src"), &Path::new("/project/src/main.rs"), "utils");
// Result: Some("utils/mod.rs")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [GraphIndexTool](GraphIndexTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [rust_test_tags](rust_test_tags.md)
- [rust_mod_targets](rust_mod_targets.md)
- [rust_test_tags_detects_test_and_tokio_test](rust_test_tags_detects_test_and_tokio_test.md)
<!-- OMEN:SEE_ALSO:END -->
