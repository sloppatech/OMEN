## ScpSupplementBlock

**Syntax:**
```rs
pub struct ScpSupplementBlock {
    pub kind: String,
    pub title: String,
    pub provider: String,
    pub text: String,
}
```

**Description:**
Represents a structured block of supplemental information within the context pipeline. It encapsulates metadata (kind, title, provider) and the actual content payload.

**Example:**
```rs
let supplement = ScpSupplementBlock {
    kind: "note".to_string(),
    title: "Additional Info".to_string(),
    provider: "System".to_string(),
    text: "Reference data for processing.".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [sanitize_for_filename](sanitize_for_filename.md)
<!-- OMEN:SEE_ALSO:END -->
