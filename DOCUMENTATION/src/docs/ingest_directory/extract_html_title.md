## extract_html_title

**Syntax:**
```rs
fn extract_html_title(html: &str) -> Option<String>
```

**Description:**
Extracts the title text from an HTML string by matching the `<title>` tag and decoding any basic HTML entities found within it. Returns `None` if no title is found or if the extracted content is empty after trimming.

**Parameters:**
- `html` — The input HTML string to search for a title.

**Returns:**
An optional string containing the trimmed, decoded title text if found and non-empty; otherwise returns `None`.

**Example:**
```rs
let html = "<html><head><title>My Page Title</title></head></html>";
if let Some(title) = extract_html_title(html) {
    println!("Found title: {}", title); // Prints "Found title: My Page Title"
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [decode_basic_html_entities](decode_basic_html_entities.md)
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
- [IngestDirectoryOptions](IngestDirectoryOptions.md)
<!-- OMEN:SEE_ALSO:END -->
