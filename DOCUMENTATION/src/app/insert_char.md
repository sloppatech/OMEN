## insert_char

**Syntax:**
```rs
fn insert_char(s: &mut String, char_idx: usize, c: char)
```

**Description:**
Inserts a character at the specified logical index within a mutable string. It calculates the correct byte offset by iterating through character indices to ensure valid Unicode handling before performing the insertion.

**Parameters:**
- `s` — A mutable reference to a `String` where the character will be inserted.
- `char_idx` — The zero-based logical position (character count) at which to insert `c`. If greater than the string length, the character is appended.
- `c` — The `char` value to insert into the string.

**Returns:**
None (procedure).

**Example:**
```rs
let mut s = String::from("Hello");
insert_char(&mut s, 5, '!');
// s now contains "Hello!"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [Snippet](Snippet.md)
- [App](App.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
