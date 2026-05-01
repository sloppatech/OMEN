## max_file_chars_budgeting_is_deterministic

**Syntax:**
```rs
fn max_file_chars_budgeting_is_deterministic()
```

**Description:**
Verifies that the file character budget calculation is deterministic when auto-tuning is enabled. It confirms that a configuration with an 8,000 token limit and 20,000 character limit correctly derives a specific maximum file size (3,200 characters) for a given input context.

**Parameters:**
None

**Returns:**
N/A (This is a unit test function using assertions to verify behavior).

**Example:**
```rs
// Unit test case demonstrating deterministic budgeting logic
fn max_file_chars_budgeting_is_deterministic() {
    let mut cfg = crate::config::ContextPipelineConfig::default();
    cfg.max_total_tokens_est = 8000;
    cfg.max_file_chars = 20_000;
    cfg.auto_tune_max_file_chars = true;

    // Asserts that the calculated limit is deterministic for the given inputs
    assert_eq!(choose_max_file_chars(&cfg, 10), 3200);
    assert_eq!(estimate_tokens_from_chars(3200), 800);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_tokens_from_chars](estimate_tokens_from_chars.md)
- [choose_max_file_chars](choose_max_file_chars.md)
- [parse_representation](parse_representation.md)
- [parse_scp_hash](parse_scp_hash.md)
- [parse_codebase_search_paths](parse_codebase_search_paths.md)
- [BuiltStructuredContext](BuiltStructuredContext.md)
- [ScpPlanItem](ScpPlanItem.md)
- [ScpSupplementBlock](ScpSupplementBlock.md)
<!-- OMEN:SEE_ALSO:END -->
