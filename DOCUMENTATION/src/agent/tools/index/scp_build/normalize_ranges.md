## normalize_ranges

**Syntax:**
```rs
fn normalize_ranges(
    ranges: &[(usize, usize)],
    total_lines: usize,
    context_lines: usize,
    merge_gap_lines: usize,
    max_ranges: usize,
) -> Vec<(usize, usize)>
```

**Description:**  
Normalizes line ranges by applying context padding, merging overlapping/close ranges, and limiting output count.

**Parameters:**
- `ranges` — Input list of (start, end) line range pairs to process
- `total_lines` — Total number of lines in the source document
- `context_lines` — Number of additional lines to add before/after each range
- `merge_gap_lines` — Maximum gap size between ranges to merge them together
- `max_ranges` — Upper limit for number of returned ranges

**Returns:**  
Sorted and merged list of normalized (start, end) line ranges after applying context padding, merging logic, and truncation.

**Example:**
```rs
let result = normalize_ranges(
    &[(10, 20), (30, 40)], 
    100, 
    5, 
    7, 
    3
);
// Result: [(5, 25), (30, 45)] after merging close ranges and applying context padding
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
- [ranges_for_file](ranges_for_file.md)
<!-- OMEN:SEE_ALSO:END -->
