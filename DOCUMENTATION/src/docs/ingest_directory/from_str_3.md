## from_str

**Syntax:**
```rs
pub fn from_str(s: &str) -> Self
```

**Description:**
Parses a string input to determine the appropriate `IngestMode` variant by converting it to lowercase and matching against known aliases. Returns `ModuleSummaries` for recognized keywords or `Default` otherwise.

**Parameters:**
- `s` — The string slice to parse and match against valid mode identifiers.

**Returns:**
The corresponding enum variant: `Self::ModuleSummaries` if the input matches "module_summaries", "module-summary", or "module_summaries_only"; otherwise, returns `Self::Default`.

**Example:**
```rs
// Returns ModuleSummaries
let mode = IngestMode::from_str("MODULE-SUMMARIES"); 

// Returns Default
let default_mode = IngestMode::from_str("unknown_option");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_str](from_str.md)
- [from_str](from_str_2.md)
- [IngestScope](IngestScope.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [IngestCorpus](IngestCorpus.md)
- [default_krate](default_krate.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
<!-- OMEN:SEE_ALSO:END -->
