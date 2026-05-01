## ScpPlanItem

**Syntax:**
```rs
pub struct ScpPlanItem {
    pub path: String,
    pub score: i64,
    pub reasons: Vec<String>,
}
```

**Description:**
Represents a single item in the SCP (System Configuration Plan) context pipeline. It encapsulates the execution path, a numerical confidence score, and an explanation of why this plan was selected.

**Parameters:**
- `path` — The string representation of the execution path or configuration sequence.
- `score` — An `i64` value indicating the calculated priority or confidence level for this item.
- `reasons` — A vector of strings providing human-readable explanations supporting the selection of this plan.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
