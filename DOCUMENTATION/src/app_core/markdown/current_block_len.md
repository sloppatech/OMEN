## current_block_len

**Syntax:**
```rs
fn current_block_len(&self) -> usize
```

**Description:**
Calculates the total character length of all visible text segments within the currently active markdown block. It returns zero if no block is currently selected.

**Returns:**
The total number of characters in the content of the current block.

**Example:**
```rs
// Assuming self represents a document state with a populated current_block
let length = self.current_block_len(); // Returns 12 for "Hello world"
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
