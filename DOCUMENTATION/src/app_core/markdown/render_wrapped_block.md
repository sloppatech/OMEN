## render_wrapped_block

**Syntax:**
```rs
fn render_wrapped_block(
    kind: LineKind,
    first_prefix: Vec<Segment>,
    continuation_prefix: Vec<Segment>,
    segments: Vec<Segment>,
    width: usize,
) -> Vec<RenderLine>
```

**Description:**
This function takes raw content segments and wraps them into multiple lines of `RenderLine` structures, respecting a maximum specified width and applying appropriate prefixes for the first line versus continuation lines. It handles paragraph separation based on newline characters within the input segments.

**Parameters:**
- `kind` — The type or kind of block being rendered (e.g., code, quote).
- `first_prefix` — Segments to apply as a prefix only to the very first line of the wrapped block.
- `continuation_prefix` — Segments to apply as a prefix to all lines after the first line.
- `segments` — The input content segments that need to be formatted and wrapped.
- `width` — The maximum allowed character width (in code units) for each rendered line.

**Returns:**
A vector of `RenderLine` structures, where each element represents a fully formatted, width-constrained line of the wrapped block.

**Example:**
```rs
// Assuming 'content' holds segments and 'width' is 40
let lines = render_wrapped_block(
    CodeKind,          // kind
    vec![Segment::new(">> ")], // first_prefix (e.g., for a code block start)
    vec![],            // continuation_prefix
    content,           // segments
    40                  // width
);

// 'lines' will contain the wrapped and prefixed lines ready for rendering.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [Segment](Segment.md)
- [new](new.md)
- [segments_to_chars](segments_to_chars.md)
- [build_line](build_line.md)
- [prefix_width](prefix_width.md)
<!-- OMEN:SEE_ALSO:END -->
