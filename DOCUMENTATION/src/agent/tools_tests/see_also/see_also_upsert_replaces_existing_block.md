## see_also_upsert_replaces_existing_block

**Syntax:**
```rs
fn upsert_see_also_block(base: &str, new_block: Option<&str>) -> String
```

**Description:**
Replaces an existing `OMEN:SEE_ALSO` block within a documentation string with a newly provided one. If the base document contains the marker range, it is removed and substituted; otherwise, the new content can be appended or handled based on implementation logic (here specifically replaces the block).

**Parameters:**
- `base` — The original documentation text containing potential markers.
- `new_block` — The replacement markdown content to insert between the markers.

**Returns:**
The resulting string with the updated `OMEN:SEE_ALSO` section, preserving all other content.

**Example:**
```rs
let base = "## Thing\n\n\n";
let new_block = "<!-- OMEN:SEE_ALSO:BEGIN -->\n**See also:**\n- [Y](./Y.md)\n<!-- OMEN:SEE_ALSO:END -->\n";
let out = upsert_see_also_block(base, Some(new_block));
// Result contains "- [Y](./Y.md)" and excludes "old"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [see_also_block_is_marker_delimited](see_also_block_is_marker_delimited.md)
<!-- OMEN:SEE_ALSO:END -->
