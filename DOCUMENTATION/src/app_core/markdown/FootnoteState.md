## FootnoteState

**Syntax:**
```rs
struct FootnoteState {
    label: String,
    used_marker: bool,
}
```

**Description:**
A container used internally to track the state of a specific footnote during Markdown parsing, holding its label and whether its marker has already been consumed.

**Example:**
```rs
// Initializing a new state for a footnote labeled 'ref1'.
let initial_state = FootnoteState {
    label: "ref1".to_string(), 
    used_marker: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
<!-- OMEN:SEE_ALSO:END -->
