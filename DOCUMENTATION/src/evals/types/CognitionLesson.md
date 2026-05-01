## CognitionLesson

**Syntax:**
```rs
pub struct CognitionLesson {
    pub lesson_id: String,
    pub source_kind: String,
    pub source_id: String,
    pub source_run_id: String,
    pub text: String,
    pub updated_at_rfc3339: String,
}
```

**Description:**
Represents a structured lesson entry containing processed text and metadata linked to a specific evaluation source run.

**Parameters:**
- `lesson_id` — Unique identifier for the lesson.
- `source_kind` — The category or type of the originating source.
- `source_id` — Identifier for the specific source entity.
- `source_run_id` — Identifier for the associated execution run.
- `text` — The raw or processed textual content of the lesson.
- `updated_at_rfc3339` — Timestamp of the last update in RFC3339 format.

**Example:**
```rs
let lesson = CognitionLesson {
    lesson_id: "L-123".to_string(),
    source_kind: "doc".to_string(),
    source_id: "src-456".to_string(),
    source_run_id: "run-789".to_string(),
    text: "Lesson content goes here.".to_string(),
    updated_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
<!-- OMEN:SEE_ALSO:END -->
