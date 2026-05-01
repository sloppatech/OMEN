## flush_table

**Syntax:**
```rs
flush_table()
```

**Description:**
Renders the stored table structure contained within the object's state into the output lines buffer. This process calculates and appends the necessary markdown syntax for both the initial and continuation parts of the table block.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// Assuming 'self' holds the current formatting context
self.flush_table(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_prefix](base_prefix.md)
- [render_table_block](render_table_block.md)
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
<!-- OMEN:SEE_ALSO:END -->
