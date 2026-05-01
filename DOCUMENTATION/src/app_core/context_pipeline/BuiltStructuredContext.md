## BuiltStructuredContext

**Syntax:**
```rs
pub struct BuiltStructuredContext {
    pub scp_hash: String,
    pub prompt: String,
    pub files: Vec<String>,
    pub representation: String,
    pub plan_items: Vec<ScpPlanItem>,
    pub supplements: Vec<ScpSupplementBlock>,
}
```

**Description:**
Represents a fully constructed context state containing the execution hash, user prompt, file list, and structured planning data required for pipeline processing.

**Parameters:**
- `scp_hash` — Unique identifier string for the specific context instance.
- `prompt` — The original user input or instruction driving the operation.
- `files` — Collection of file paths associated with this context.
- `representation` — A serialized or formatted view of the current state.
- `plan_items` — List of structured plan items derived during execution.
- `supplements` — Additional contextual blocks used to enrich the response.

**Example:**
```rs
let ctx = BuiltStructuredContext {
    scp_hash: "abc123".to_string(),
    prompt: "Analyze logs".to_string(),
    files: vec!["/var/log/syslog".to_string()],
    representation: "State-A".to_string(),
    plan_items: vec![ScpPlanItem { id: 1, title: "Parse" }],
    supplements: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
