## grapheme_count

**Syntax:**
```rs
pub fn grapheme_count(text: &str) -> usize;
```

**Description:**
Calculates the number of Unicode grapheme clusters (user-perceived characters) in a given string. This accounts for combined characters, such as emojis with flags or accented letters treated as single units.

**Parameters:**
- `text` — The input string slice to analyze.

**Returns:**
The total count of grapheme clusters found within the text.

**Example:**
```rs
// Counts "👨‍👩‍👧‍👦" as 1 grapheme, not 6 codepoints
let emoji_text = "Hello 👨‍👩‍👧‍👦";
assert_eq!(grapheme_count(emoji_text), 7);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
