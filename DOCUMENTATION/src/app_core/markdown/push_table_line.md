## push_table_line

**Syntax:**
```rs
push_table_line(
    lines: &mut Vec<RenderLine>, 
    first_visual_line: &mut bool, 
    first_prefix: &[Segment], 
    continuation_prefix: &[Segment], 
    text: String, 
    style: Style, 
    source_idx: usize
)
```

**Description:**
Pushes a complete line segment into the rendering queue, handling whether it is the initial (first visual) row or a continuation of a table. It automatically sets `first_visual_line` to false after use.

**Parameters:**
- `lines`: The mutable vector where the rendered table lines will be stored.
- `first_visual_line`: A boolean pointer indicating if this is the very first visual line being processed in the current table block.
- `first_prefix`: Segments used as a prefix for the initial row of the table (e.g., column headers).
- `continuation_prefix`: Segments used as a prefix for subsequent rows within the same table.
- `text`: The main textual content for this specific line segment.
- `style`: The rendering style associated with the text content.
- `source_idx`: The source index of the processed markdown block.

**Example:**
```rs
// Assuming 'lines' is initialized and represents the current render output
let mut first = true; 
push_table_line(
    &mut lines, 
    &mut first, 
    header_prefix, 
    continuation_prefix, 
    "Row content".to_string(), 
    Style::Default, 
    source_index
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RenderLine](RenderLine.md)
- [Segment](Segment.md)
- [build_table_render_line](build_table_render_line.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
