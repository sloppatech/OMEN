## chunking_is_deterministic

**Syntax:**
```rs
fn chunk_chars(text: &str, size: usize) -> Vec<&str>
// (Called within the test `chunking_is_deterministic`)
```

**Description:**
This function splits a string into fixed-size chunks of characters. The `chunking_is_deterministic` unit test verifies that splitting "abcdefghijklmnopqrstuvwxyz" with a chunk size of 10 consistently produces exactly three specific segments in order.

**Parameters:**
- `text` — The input string to be split.
- `size` — The maximum number of characters per chunk.

**Returns:**
A vector containing the resulting substrings, preserving the original order.

**Example:**
```rs
// Minimal usage example derived from the test logic
let text = "abcdefghijklmnopqrstuvwxyz";
let chunks = chunk_chars(text, 10);
// Result: ["abcdefghij", "klmnopqrst", "uvwxyz"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [chunk_chars](chunk_chars.md)
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
<!-- OMEN:SEE_ALSO:END -->
