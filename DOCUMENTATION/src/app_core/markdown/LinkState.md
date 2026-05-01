## LinkState

**Syntax:**
```rs
struct LinkState {
    start_len: usize,
    dest: String,
    is_image: bool,
}
```

**Description:**
A structure used to hold contextual information when parsing markdown links or images, including the starting position and destination.

**Parameters:**
- `start_len`: The length (in bytes) from which the link content begins in the source text.
- `dest`: The target URL or path for the link/image.
- `is_image`: A boolean flag indicating if the current state represents an image rather than a standard hyperlink.

**Example:**
```rs
// Example instantiation when parsing an image tag
let state = LinkState { 
    start_len: 50, 
    dest: "image/logo.png".to_string(), 
    is_image: true 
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
