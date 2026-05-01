## moa_filters_to_selfmod_schema_and_selects_smallest_valid_candidate

**Syntax:**
```rs
async fn moa_filters_to_selfmod_schema_and_selects_smallest_valid_candidate()
```

**Description:**
Tests that the `select_selfmod_plan_call` function correctly identifies and selects the candidate with the smallest code difference when configured for "min_diff_passing". It verifies selection logic, reporting metrics, and LLM call parameters like temperature.

**Parameters:**
- None (This is an asynchronous test function).

**Returns:**
N/A (Test function does not return a value; it asserts invariants via `assert_eq!` macros).

**Example:**
```rs
// Minimal usage context within the test suite:
let cfg = Config::default();
cfg.selfmod.candidate_count = 2;
cfg.selfmod.candidate_selection = "min_diff_passing".to_string();

let (selected, report) = select_selfmod_plan_call(
    &llm,
    &session,
    "fix the bug",
    &[selfmod_schema(), read_file_schema()],
    &cfg,
).await?;

assert_eq!(selected.id, "tc-2"); // Verifies smallest diff selection
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [make_session](make_session.md)
- [selfmod_schema](selfmod_schema.md)
- [read_file_schema](read_file_schema.md)
- [selfmod_call](selfmod_call.md)
- [response_with_tool_calls](response_with_tool_calls.md)
- [sampling_temperature](sampling_temperature.md)
<!-- OMEN:SEE_ALSO:END -->
