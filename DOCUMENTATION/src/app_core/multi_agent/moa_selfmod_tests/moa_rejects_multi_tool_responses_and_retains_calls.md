## moa_rejects_multi_tool_responses_and_retains_calls

**Syntax:**
```rs
async fn moa_rejects_multi_tool_responses_and_retains_calls()
```

**Description:**
This test verifies that the Multi-Orchestrator Agent (MOA) correctly rejects candidate plans containing an invalid number of tool calls and retains valid candidates. It ensures that the system discards plans exceeding the configured `candidate_count` or violating tool constraints while preserving the call history for analysis.

**Parameters:**
None (Test case function).

**Returns:**
N/A (Unit test procedure).

**Example:**
```rs
// Minimal usage context within a test suite:
let llm = MockLlm::new(vec![
    response_with_tool_calls(vec![
        selfmod_call("tc-1", "src/one.rs", "@@\n-old\n+new\n"),
        read_file_call("tc-2"), // Triggers rejection due to count
    ]),
    response_with_tool_calls(vec![selfmod_call(
        "tc-3",
        "src/two.rs",
        "@@\n-old\n+new\n",
    )]),
]);

let (selected, report) = select_selfmod_plan_call(&llm, &session, "fix the bug", schemas, &cfg).await?;
assert_eq!(selected.id, "tc-3"); // The valid single-call plan is selected.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [make_session](make_session.md)
- [selfmod_schema](selfmod_schema.md)
- [read_file_schema](read_file_schema.md)
- [selfmod_call](selfmod_call.md)
- [read_file_call](read_file_call.md)
- [response_with_tool_calls](response_with_tool_calls.md)
<!-- OMEN:SEE_ALSO:END -->
