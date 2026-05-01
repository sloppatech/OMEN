## moa_defaults_to_first_passing_selection

**Syntax:**
```rs
async fn moa_defaults_to_first_passing_selection()
```

**Description:**
Test function that verifies the MOA self-modification system defaults to "first_passing" candidate selection when no explicit configuration is provided. It confirms that the first valid self-modification candidate (tc-1) is selected over subsequent candidates.

**Parameters:**
None - This is a unit test function.

**Returns:**
N/A - Test function does not return values; uses assertions to validate expected behavior.

**Example:**
```rs
// When using default configuration, first passing candidate is automatically selected:
let mut cfg = Config::default(); // candidate_selection defaults to "first_passing"
let (selected, report) = select_selfmod_plan_call(&llm, &session, prompt, schemas, &cfg).await?;

assert_eq!(selected.id, "tc-1");  // First valid candidate chosen
assert_eq!(report.selected_index, 0);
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
