## chunk_chars

**Syntax:**
```rs
fn chunk_chars(text: &str, chunk_chars: usize) -> Vec<String>
```

**Description:**
Splits the input text into a vector of strings, where each string contains at most `chunk_chars` characters. The function automatically filters out any resulting chunks that consist solely of whitespace.

**Parameters:**
- `text` — The source string to be split into chunks.
- `chunk_chars` — The maximum number of characters allowed in each chunk.

**Returns:**
A `Vec<String>` containing the non-whitespace chunks derived from the input text.

**Example:**
```rs
let result = chunk_chars("Hello, world!", 5);
// Result: ["Hello", ", wor", "ld!"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
- [IngestReport](IngestReport.md)
<!-- OMEN:SEE_ALSO:END -->
