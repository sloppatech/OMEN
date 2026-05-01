## is_meaningful_name

**Syntax:**
```rs
fn is_meaningful_name(name: &str) -> bool
```

**Description:**
Determines whether an identifier string qualifies as meaningful for indexing purposes. The function rejects names that are too short, start with a private underscore prefix, or lack distinct naming characters like mixed case, underscores, or hyphens.

**Parameters:**
- `name` — The identifier string to evaluate.

**Returns:**
True if the name meets length and casing criteria for meaningfulness; otherwise false.

**Example:**
```rs
let is_meaningful = is_meaningful_name("calculateTotal"); // true
let is_private = is_meaningful_name("_internalVar");      // false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [new](new.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
<!-- OMEN:SEE_ALSO:END -->
