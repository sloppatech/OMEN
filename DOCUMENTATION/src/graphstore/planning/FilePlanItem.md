## FilePlanItem

**Syntax:**
```rs
pub struct FilePlanItem {
    pub path: String,
    pub score: i64,
    pub reasons: Vec<String>,
}
```

**Description:**
Represents a single item in the file planning result, containing the file's location, its prioritization score, and the rationale for that selection.

**Parameters:**
- `path` — The absolute or relative path to the file being planned.
- `score` — An integer value indicating the priority or relevance of this file (higher is generally better).
- `reasons` — A list of human-readable strings explaining why this file was selected or prioritized.

**Example:**
```rs
let item = FilePlanItem {
    path: "/src/main.rs".to_string(),
    score: 100,
    reasons: vec!["High relevance to query".to_string()],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FilePlan](FilePlan.md)
- [extract_query_tokens](extract_query_tokens.md)
- [plan_files_for_query](plan_files_for_query.md)
<!-- OMEN:SEE_ALSO:END -->
