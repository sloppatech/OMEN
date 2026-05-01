## base_prefix

**Syntax:**
```rs
&self (source_idx: usize, continuation_only: bool) -> Vec<Segment>
```

**Description:**
Generates the segment list representing the structural prefix of a block element, including indicators for blockquotes and indentation.

**Parameters:**
- `source_idx` — The starting index in the source document used for all segments within this prefix.
- `continuation_only` — If true, only generates whitespace padding based on preceding item markers; otherwise, it generates full structural prefixes (including quote indicators).

**Returns:**
A vector of `Segment` structures representing the calculated base prefix.

**Example:**
```rs
// Get the initial prefix segments for a blockquote context at source index 10.
let prefix = self.base_prefix(10, false);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Segment](Segment.md)
- [new](new.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
