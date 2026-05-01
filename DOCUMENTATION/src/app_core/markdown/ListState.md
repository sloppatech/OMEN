## ListState

**Syntax:**
```rs
struct ListState {
    ordered: bool,
    next_index: u64,
}
```

**Description:**
A structure used to maintain the current state when processing markdown list items, tracking whether the list is ordered and what index to use next.

**Parameters:**
None (This is a data structure definition).

**Returns:**
N/A

**Example:**
```rs
let initial_state = ListState {
    ordered: true,
    next_index: 1,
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
- [ItemState](ItemState.md)
- [FootnoteState](FootnoteState.md)
<!-- OMEN:SEE_ALSO:END -->
