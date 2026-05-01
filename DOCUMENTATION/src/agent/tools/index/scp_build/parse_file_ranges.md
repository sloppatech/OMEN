## parse_file_ranges

**Syntax:**
```rs
fn parse_file_ranges(
    v: Option<&serde_json::Value>,
) -> std::collections::BTreeMap<String, Vec<(usize, usize)>>
```

**Description:**
Parses a JSON value into a map of file paths to sorted line range pairs. It validates the input structure and normalizes ranges where the start exceeds the end.

**Parameters:**
- `v` — An optional reference to a JSON value expected to be an object mapping strings to arrays of two-element integer arrays representing ranges.

**Returns:**
A `BTreeMap` where keys are file names (strings) and values are vectors of `(start, end)` line range tuples. Invalid entries or non-conforming data types are skipped.

**Example:**
```rs
// Input JSON: {"file.txt": [[10, 20], [5, 3]]}
// Output Map: {"file.txt" => [(5, 3), (10, 20)]} 
// Note: The range (5, 3) is normalized to (3, 5) in the actual implementation logic.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [ranges_for_file](ranges_for_file.md)
- [normalize_ranges](normalize_ranges.md)
<!-- OMEN:SEE_ALSO:END -->
