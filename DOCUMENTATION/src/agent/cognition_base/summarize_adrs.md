## summarize_adrs

**Syntax:**
```rust
fn summarize_adrs() -> Vec<String>
```

**Description:**
Scans the `adr` subdirectory for Markdown files to generate a summary of Architectural Decision Records. It extracts the filename, status, and title from each file, returning up to 12 results sorted alphabetically.

**Parameters:**
None

**Returns:**
A vector of formatted strings (e.g., `"filename — Status — Title"`). Returns an empty vector if the directory does not exist or cannot be read.

**Example:**
```rust
let summary = summarize_adrs();
for line in summary {
    println!("{}", line);
}
// Output example: "001-initial-design.md — Accepted — Initial Design"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [short_hash](short_hash.md)
- [tool_signatures](tool_signatures.md)
<!-- OMEN:SEE_ALSO:END -->
