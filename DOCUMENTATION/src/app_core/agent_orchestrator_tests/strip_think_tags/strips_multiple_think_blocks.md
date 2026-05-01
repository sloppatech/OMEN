## strips_multiple_think_blocks

**Syntax:**
```rs
fn strips_multiple_think_blocks()
```

**Description:**
This function serves as a comprehensive unit test demonstrating that text containing multiple instances of `<think>...</think>` tags can have all internal content stripped, leaving only the surrounding text.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// Tests stripping multiple think blocks in sequence
let input = "<think>first</think>response<think>second</think> continues";
assert_eq!(strip_think_tags(input), "response continues");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strips_single_think_block](strips_single_think_block.md)
- [passthrough_when_no_think_tags](passthrough_when_no_think_tags.md)
- [unclosed_think_tag_preserves_remainder](unclosed_think_tag_preserves_remainder.md)
- [empty_think_block](empty_think_block.md)
- [trims_whitespace_after_stripping](trims_whitespace_after_stripping.md)
<!-- OMEN:SEE_ALSO:END -->
