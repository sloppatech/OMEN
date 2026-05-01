## build_line

**Syntax:**
```rs
fn build_line(kind: LineKind, prefix: Vec<Segment>, body: Vec<StyledChar>) -> RenderLine
```

**Description:**
Constructs a complete `RenderLine` structure by combining an overall line kind, an optional styled segment prefix, and the main body content.

**Parameters:**
- `kind` — The structural type of the line (e.g., paragraph, code).
- `prefix` — A vector of segments defining mandatory styling or initial text that precedes the body.
- `body` — A vector of styled characters representing the primary visible content of the line.

**Returns:**
A fully constructed `RenderLine` containing all necessary metadata and character data for rendering.

**Example:**
```rs
// Assuming 'kind' is defined and segments/chars are prepared
let line = build_line(Paragraph, vec![Segment::new(/* ... */)], vec![StyledChar { ch: 'H', style: Style::Bold, source_idx: 0 }]);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [Segment](Segment.md)
- [new](new.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
