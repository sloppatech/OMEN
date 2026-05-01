## normalize_lesson_text

**Syntax:**
```rs
fn normalize_lesson_text(text: &str) -> String
```

**Description:**
Normalizes a string by collapsing all contiguous whitespace characters into single spaces and removing leading/trailing whitespace.

**Parameters:**
- `text` — The input string slice to be processed.

**Returns:**
A new `String` containing the normalized text.

**Example:**
```rs
let input = "  Multiple   spaces\nand\ttabs  ";
let output = normalize_lesson_text(input);
assert_eq!(output, "Multiple spaces and tabs");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [persist_lessons_from_analysis](persist_lessons_from_analysis.md)
- [persist_raw_lessons](persist_raw_lessons.md)
- [lesson_id_for_text](lesson_id_for_text.md)
- [lesson_ids_dedupe_on_normalized_text](lesson_ids_dedupe_on_normalized_text.md)
<!-- OMEN:SEE_ALSO:END -->
