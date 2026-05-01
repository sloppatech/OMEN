## render_map

**Syntax:**
```rs
fn render_map(&self, selected: &[(Tag, f64)], root: &Path) -> Result<String>
```

**Description:**
Generates a formatted text representation of the provided code tags (symbols), grouping them by their relative file paths. It constructs a readable map where each file is listed with its associated tags and line numbers.

**Parameters:**
- `selected` — A slice of tuples containing `Tag` items and their relevance scores to be rendered.
- `root` — The base directory path used to resolve the full display path for each relative filename in the tags.

**Returns:**
A formatted string where files are headers followed by indented tag details (kind, name, line), or an error if the path resolution fails.

**Example:**
```rs
let output = indexer.render_map(&tags, &project_root)?;
// Output:
// /path/to/project/src/main.rs:
//   fn main (line 10)
//   struct Config (line 25)
// /path/to/project/src/utils.rs:
//   fn parse (line 3)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [new](new.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
<!-- OMEN:SEE_ALSO:END -->
