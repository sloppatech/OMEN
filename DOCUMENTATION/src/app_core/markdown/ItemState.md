## ItemState

**Syntax:**
```rs
struct ItemState {
    marker: String,
    used_marker: bool,
}
```

**Description:**
Represents the current state information for a list item being processed, tracking its marker and usage status.

**Parameters:**
- `marker` — The string used as a visual indicator or bullet point for the item.
- `used_marker` — A boolean indicating whether the designated marker has been utilized during processing.

**Example:**
```rs
let state = ItemState { 
    marker: "* ", 
    used_marker: false 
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
- [FootnoteState](FootnoteState.md)
<!-- OMEN:SEE_ALSO:END -->
