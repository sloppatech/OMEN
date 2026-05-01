## estimate_tokens_heuristic

**Syntax:**
```rs
fn estimate_tokens_heuristic(text: &str) -> usize;
```

**Description:**
Estimates the token count of a given text string using a deterministic heuristic suitable for performance-critical contexts. It calculates one token per four characters, ensuring the result is at least 1.

**Parameters:**
- `text` — The input string to estimate tokens for.

**Returns:**
A `usize` representing the estimated number of tokens (minimum value of 1).

**Example:**
```rs
// For a text like "Hello World", this returns max(13 / 4, 1) = 4
let count = estimate_tokens_heuristic("Hello World"); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [parse_file_ranges](parse_file_ranges.md)
- [ranges_for_file](ranges_for_file.md)
- [normalize_ranges](normalize_ranges.md)
<!-- OMEN:SEE_ALSO:END -->
