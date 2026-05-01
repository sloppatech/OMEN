## make_relative

**Syntax:**
```rs
fn make_relative(&mut self, text: &str) -> Result<String>
```

**Description:**
Validates that input does not contain the outdent marker and normalizes indentation relative to the previous line. Reduced indentation levels are replaced with marker characters instead of whitespace.

**Parameters:**
- `text` — The source string to process for relative indentation adjustments.

**Returns:**
A normalized string where indentation reflects structural changes, or an error if the input contains the reserved marker character.

**Example:**
```rs
let new_text = agent.make_relative("    line1\n  line2")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [split_lines](split_lines.md)
- [new](new.md)
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [strip_blank_lines](strip_blank_lines.md)
- [exact_search_and_replace](exact_search_and_replace.md)
<!-- OMEN:SEE_ALSO:END -->
