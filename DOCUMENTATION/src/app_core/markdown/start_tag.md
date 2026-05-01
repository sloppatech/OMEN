## start_tag

**Syntax:**
```rs
fn start_tag(&mut self, tag: Tag<'_>, start_char: usize)
```

**Description:**
This method processes an incoming Markdown `Tag`, executing the necessary state changes (e.g., starting blocks, updating counters, pushing states onto stacks) required by that specific markdown element type during parsing.

**Parameters:**
- `tag` — The parsed Markdown tag representing the current block or inline element encountered.
- `start_char` — The character position in the input source where this tag started.

**Returns:**
None.

**Example:**
```rs
// Called internally by the parser when a new markdown token is recognized.
self.start_tag(Tag::Heading { level: 2, .. }, char_index);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ListState](ListState.md)
- [ItemState](ItemState.md)
- [FootnoteState](FootnoteState.md)
- [LinkState](LinkState.md)
- [TableBuilder](TableBuilder.md)
- [new](new.md)
- [start_paragraph](start_paragraph.md)
- [start_heading](start_heading.md)
<!-- OMEN:SEE_ALSO:END -->
