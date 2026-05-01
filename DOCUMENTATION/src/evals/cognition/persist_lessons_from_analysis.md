## persist_lessons_from_analysis

**Syntax:**
```rs
pub(super) async fn persist_lessons_from_analysis(analysis: &EvalAnalysis) -> Result<()>
```

**Description:**
Updates the persistent JSON storage with new lessons extracted from an evaluation analysis. The function merges new findings into existing records, deduplicating by lesson ID and maintaining a sorted list of the most recent entries up to a defined maximum capacity.

**Parameters:**
- `analysis` — A reference to the `EvalAnalysis` containing the new lesson strings (`remember`) and associated metadata (eval and run IDs).

**Returns:**
An empty `Result<()>` on success, or an error if the file writing process fails.

**Example:**
```rs
let analysis = EvalAnalysis {
    eval_id: "eval_001".to_string(),
    run_id: "run_99".to_string(),
    remember: vec!["Always validate input bounds.".to_string()],
    // ... other fields
};

persist_lessons_from_analysis(&analysis).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_lesson_text](normalize_lesson_text.md)
- [lesson_id_for_text](lesson_id_for_text.md)
- [persist_raw_lessons](persist_raw_lessons.md)
- [lesson_ids_dedupe_on_normalized_text](lesson_ids_dedupe_on_normalized_text.md)
<!-- OMEN:SEE_ALSO:END -->
