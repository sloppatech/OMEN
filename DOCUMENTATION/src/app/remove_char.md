## remove_char

**Syntax:**
```rs
fn remove_char(s: &mut String, char_idx: usize)
```

**Description:**
Removes the character at the specified index from the given `String`. It handles Unicode grapheme clusters correctly by calculating byte indices based on character positions. If the index is out of bounds, no changes are made to the string.

**Parameters:**
- `s` — The mutable reference to a `String` where the character will be removed.
- `char_idx` — The zero-based index of the character to remove.

**Example:**
```rs
let mut s = String::from("Hello, World!");
remove_char(&mut s, 7); // Removes 'W'
// Result: "Hello, orld!"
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
