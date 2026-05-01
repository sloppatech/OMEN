## persist_session_last_scp

**Syntax:**
```rs
fn persist_session_last_scp(
    output_dir: &str,
    session_id: &str,
    built: &BuiltStructuredContext,
    query: &str,
) -> anyhow::Result<String>
```

**Description:**
Writes the current structured context and plan details to two JSON files in the specified output directory. It returns the serialized plan text on success or an error if file operations fail.

**Parameters:**
- `output_dir` — The directory path where the session files will be saved.
- `session_id` — A unique identifier for the current session, sanitized for use in filenames.
- `built` — A reference to a `BuiltStructuredContext` containing the SCP hash, representation, supplements, and plan items.
- `query` — The original query string that generated this context.

**Returns:**
The pretty-printed JSON string representing the full plan structure (`plan_text`).

**Example:**
```rs
let result = persist_session_last_scp(
    "./output",
    "sess_12345",
    &built_context,
    "Find all files modified today"
);

match result {
    Ok(plan_json) => println!("Plan saved: {}", plan_json),
    Err(e) => eprintln!("Failed to persist session: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [sanitize_for_filename](sanitize_for_filename.md)
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [ScpPlanItem](ScpPlanItem.md)
<!-- OMEN:SEE_ALSO:END -->
