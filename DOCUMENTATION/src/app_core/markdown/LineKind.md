## LineKind

**Syntax:**
```rs
pub enum LineKind {
    Prose,
    CodeFence,
    CodeFenceMarker(String),
    Header,
    ListItem,
}
```

**Description:**
Represents the classification of different line types encountered during Markdown parsing. It distinguishes between standard text, code blocks, markers for fenced code, headers, and list items.

**Parameters:**
- `CodeFenceMarker` — a variant holding a `String` representing the specific fence character (e.g., "```" or "~~~") used to delimit the code block.

**Example:**
```rs
// Matching against line types in a parser loop
match line.kind {
    LineKind::Header => println!("Detected a header"),
    LineKind::CodeFence => println!("Starting code block"),
    LineKind::Prose => process_text(line.content),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [annotate_and_wrap](annotate_and_wrap.md)
- [render_markdown_with_selection](render_markdown_with_selection.md)
<!-- OMEN:SEE_ALSO:END -->
