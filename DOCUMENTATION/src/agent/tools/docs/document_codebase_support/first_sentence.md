## first_sentence

Extracts the first complete sentence from a text string, returning the original text if no sentence delimiters are found.

**Syntax:**
```rs
fn first_sentence(text: &str) -> String;
```

**Description:**
This function normalizes whitespace in the input and iterates through characters to find the first occurrence of '.', '!', or '?'. It returns the trimmed substring up to that delimiter, or the original text if none are present.

**Parameters:**
- `text` — The input string to process.

**Returns:**
A `String` containing the first sentence found, or the full normalized text if no sentence-ending punctuation exists.

**Example:**
```rs
// Input: "Hello world! This is a test." -> Output: "Hello world!"
// Input: "No punctuation here"         -> Output: "No punctuation here"
// Input: ""                           -> Output: ""
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [collapse_ws](collapse_ws.md)
- [normalize_rel_path](normalize_rel_path.md)
- [sym_dir_for_file](sym_dir_for_file.md)
- [state_key_for_symbol](state_key_for_symbol.md)
- [stable_symbol_names_for_file](stable_symbol_names_for_file.md)
- [stable_name_for_tag](stable_name_for_tag.md)
- [relative_path](relative_path.md)
- [build_see_also_block](build_see_also_block.md)
<!-- OMEN:SEE_ALSO:END -->
