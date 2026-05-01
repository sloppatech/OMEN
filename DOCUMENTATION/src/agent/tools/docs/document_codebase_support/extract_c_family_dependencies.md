## extract_c_family_dependencies

**Syntax:**
```rs
fn extract_c_family_dependencies(content: &str) -> std::collections::BTreeSet<String>
```

**Description:**
Extracts a sorted set of unique header file names from C/C++ source code content by parsing `#include` directives. It supports both angle bracket `<...>` and double-quote `"..."` include syntaxes.

**Parameters:**
- `content` — The raw source code text to analyze for dependency headers.

**Returns:**
A `BTreeSet<String>` containing the extracted header file names, sorted alphabetically and deduplicated.

**Example:**
```rs
let source = r#"
#include "utils.h"
#include <vector>
#include "config.h"
// comments ignored
"#;

let deps = extract_c_family_dependencies(source);
// deps contains: ["config.h", "utils.h", "vector"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
- [upsert_see_also_block](upsert_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
