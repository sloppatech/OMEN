## flexible_search_replace

**Syntax:**
```rs
pub fn flexible_search_replace(
    original: &str,
    search: &str,
    replace: &str,
    require_unique: bool,
    fuzzy_threshold: f32,
) -> Result<Option<String>>
```

**Description:**
Attempts to locate and replace a specific string within an original text by iterating through multiple preprocessing strategies (such as stripping blank lines or normalizing indentation) combined with exact and fuzzy matching algorithms. It returns the modified string upon the first successful match found across all strategy combinations, or `None` if no valid replacement is possible.

**Parameters:**
- `original` — The source text to be searched for modification.
- `search` — The target substring pattern to locate within the original text.
- `replace` — The string content that will replace the found search term.
- `require_unique` — If true, ensures the replacement only occurs if exactly one match is identified; otherwise, allows multiple potential matches depending on strategy logic.
- `fuzzy_threshold` — A float value (0.0 to 1.0) defining the similarity threshold required for fuzzy matching algorithms to consider a match valid.

**Returns:**
- `Result<Option<String>>` — On success, returns an `Ok` containing an `Option<String>` where `Some(string)` is the modified text if a replacement was made, or `None` if no match was found after exhausting all strategies. Propagates errors encountered during preprocessing or strategy execution via the `Result`.

**Example:**
```rs
// Attempt to replace "hello" with "hi" in a string that may contain blank lines.
let input = "Hello\nworld";
match flexible_search_replace(input, "Hello", "Hi", true, 0.8) {
    Ok(Some(res)) => println!("Replaced: {}", res), // Prints: Replaced: Hi\nworld
    Ok(None) => println!("No match found"),
    Err(e) => eprintln!("Error: {:?}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Preproc](Preproc.md)
- [try_strategy](try_strategy.md)
- [strip_blank_lines](strip_blank_lines.md)
- [exact_search_and_replace](exact_search_and_replace.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [split_lines](split_lines.md)
- [score_window](score_window.md)
<!-- OMEN:SEE_ALSO:END -->
