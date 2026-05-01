## html_to_text_strips_tags_and_keeps_content

**Description:**
Verifies that the `html_to_text` function correctly extracts text content by preserving visible elements like titles and paragraphs while stripping out scripts, styles, and HTML markup.

**Parameters:**
None (Unit test for the `html_to_text` function).

**Example:**
```rs
// Minimal usage example demonstrating the expected behavior:
let html = r#"<html><head><script>alert(1)</script></head><body>Hello</body></html>"#;
let text = html_to_text(html);
assert!(text.contains("Hello")); // Content preserved
assert!(!text.contains("alert(1)")); // Script content removed
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_html_title](extract_html_title.md)
- [html_to_text](html_to_text.md)
- [IngestScope](IngestScope.md)
- [from_str](from_str.md)
- [as_label](as_label.md)
- [IngestFormat](IngestFormat.md)
- [from_str](from_str_2.md)
- [DocsIngestProgressMsg](DocsIngestProgressMsg.md)
<!-- OMEN:SEE_ALSO:END -->
