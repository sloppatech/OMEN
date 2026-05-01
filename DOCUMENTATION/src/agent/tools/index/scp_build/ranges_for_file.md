## ranges_for_file

**Syntax:**
```rs
fn ranges_for_file<'a>(
    ranges: &'a std::collections::BTreeMap<String, Vec<(usize, usize)>>,
    file_input: &str,
    validated_abs: &std::path::Path,
    cwd: &std::path::Path,
) -> Option<&'a [(usize, usize)]>
```

**Description:**
Looks up a list of line ranges for a specific file within a map. It attempts to match the input string first, then the validated absolute path, and finally the relative path derived from the current working directory.

**Parameters:**
- `ranges` — A BTreeMap containing file paths as keys and vectors of (start, end) line range tuples as values.
- `file_input` — The initial filename string to check against the map keys.
- `validated_abs` — An absolute path representation of the file used for secondary lookup.
- `cwd` — The current working directory path used to compute a relative key if the absolute match fails.

**Returns:**
A reference to a slice of line ranges `(usize, usize)` for the matching file, or `None` if no matching key is found in the map.

**Example:**
```rs
// Given a map with "src/lib.rs" -> vec![(10, 20), (30, 40)]
let result = ranges_for_file(&ranges, "src/lib.rs", &path, &cwd);
// Returns Some([(10, 20), (30, 40)]) if the key matches.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [parse_file_ranges](parse_file_ranges.md)
- [normalize_ranges](normalize_ranges.md)
<!-- OMEN:SEE_ALSO:END -->
