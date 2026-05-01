## lesson_ids_dedupe_on_normalized_text

**Syntax:**
```rs
fn lesson_ids_dedupe_on_normalized_text()
```

**Description:**
Verifies that lesson IDs are correctly deduplicated by ensuring that text with varying whitespace produces identical identifiers after normalization.

**Example:**
```rs
// Tests that extra whitespace does not result in different IDs
let a = lesson_id_for_text(&normalize_lesson_text("alpha   beta"));
let b = lesson_id_for_text(&normalize_lesson_text("alpha beta"));
assert_eq!(a, b);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_lesson_text](normalize_lesson_text.md)
- [lesson_id_for_text](lesson_id_for_text.md)
- [persist_lessons_from_analysis](persist_lessons_from_analysis.md)
- [persist_raw_lessons](persist_raw_lessons.md)
<!-- OMEN:SEE_ALSO:END -->
