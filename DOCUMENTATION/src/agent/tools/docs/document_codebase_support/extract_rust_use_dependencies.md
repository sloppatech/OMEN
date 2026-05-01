## extract_rust_use_dependencies

**Syntax:**
```rs
fn extract_rust_use_dependencies(content: &str) -> std::collections::BTreeSet<String>
```

**Description:**
Extracts the root module paths from Rust `use` and `pub use` statements within a code snippet, handling multi-line re-exports. The function normalizes the extracted labels and returns them in a sorted set.

**Parameters:**
- `content` — The source code content as a string to parse for dependency declarations.

**Returns:**
A `BTreeSet<String>` containing normalized root module paths derived from the input content, ordered alphabetically with duplicates removed.

**Example:**
```rs
// Input snippet:
use std::collections;
pub use crate::foo::{Bar, Baz};
use my_crate::utils;

let deps = extract_rust_use_dependencies(input);
// Result contains: "my_crate", "std::collections"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_dependency_label](normalize_dependency_label.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
