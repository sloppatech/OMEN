## extract_symbols

**Syntax:**
```rs
fn extract_symbols(&self, path: &str, content: &str, data: &mut IndexData)
```

**Description:**
Parses a Rust source file string to identify function, struct, trait, and enum declarations. It extracts the symbol name and location (file path and line number), storing them in the provided `IndexData` structure for indexing.

**Parameters:**
- `path` — The file system path of the source file being analyzed.
- `content` — The raw text content of the source file to be parsed.
- `data` — A mutable reference to an `IndexData` instance where extracted symbols are appended.

**Example:**
```rs
let mut index = IndexData::default();
adapter.extract_symbols("src/main.rs", "pub fn main() {}", &mut index);
// index.symbols now contains an entry for "main" pointing to "src/main.rs:1:main"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexData](IndexData.md)
- [IndexerAdapter](IndexerAdapter.md)
- [new](new.md)
- [scan_directory](scan_directory.md)
- [build_repo_map](build_repo_map.md)
- [compute_cache_key](compute_cache_key.md)
- [index_codebase](index_codebase.md)
- [search_codebase](search_codebase.md)
<!-- OMEN:SEE_ALSO:END -->
