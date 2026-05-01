## build_references

**Syntax:**
```rs
fn build_references(&self, tags: &[Tag]) -> HashMap<String, Vec<String>>
```

**Description:**
Constructs a map linking symbol names to their defining file paths by aggregating data from the provided `tags` array. It returns a hash map where each key is a tag name and the value is a list of relative filenames associated with that name.

**Parameters:**
- `tags` — An immutable slice of `Tag` objects containing metadata about code symbols, including their names and file paths.

**Returns:**
A `HashMap<String, Vec<String>>` where keys represent symbol names (e.g., function or variable identifiers) and values are vectors of relative filenames indicating where those symbols are defined.

**Example:**
```rs
let tags = vec![Tag { name: "my_func".to_string(), rel_fname: "src/util.rs".to_string() }];
let map = self.build_references(&tags);
// Result: {"my_func": ["src/util.rs"]}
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
