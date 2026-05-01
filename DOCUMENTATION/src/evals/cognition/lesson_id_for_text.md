## lesson_id_for_text

**Syntax:**
```rs
fn lesson_id_for_text(text: &str) -> String
```

**Description:**
Generates a deterministic 16-character hexadecimal identifier by computing the SHA-256 hash of the lowercase input text.

**Parameters:**
- `text` — The input string to be processed into an identifier.

**Returns:**
A `String` representing the first 8 bytes of the SHA-256 digest in hexadecimal format.

**Example:**
```rs
let id = lesson_id_for_text("Sample Lesson");
// Returns a 16-character hex string
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [persist_lessons_from_analysis](persist_lessons_from_analysis.md)
- [persist_raw_lessons](persist_raw_lessons.md)
- [normalize_lesson_text](normalize_lesson_text.md)
- [lesson_ids_dedupe_on_normalized_text](lesson_ids_dedupe_on_normalized_text.md)
<!-- OMEN:SEE_ALSO:END -->
