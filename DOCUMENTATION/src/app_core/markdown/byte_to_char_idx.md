## byte_to_char_idx

**Syntax:**
```rs
fn byte_to_char_idx(content: &str, byte_idx: usize) -> usize
```

**Description:**
Calculates the character index corresponding to a given byte offset within a string slice. It safely handles offsets that exceed the content length by clamping the effective byte range.

**Parameters:**
- `content` — The input string slice (`&str`) to search within.
- `byte_idx` — The zero-based byte index representing the desired position in the string.

**Returns:**
The number of characters present up to and including the specified byte index, which represents the character index.

**Example:**
```rs
let content = "Hello 😊 World";
// bytes 0-4 ("Hello") -> char index 5
let char_idx1 = byte_to_char_idx(content, 5); // Returns 5

// Bytes representing '😊' (e.g., 4 bytes)
// If we use a byte index past the end of the string:
let char_idx2 = byte_to_char_idx(content, 100); // Returns content length in chars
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
