## MoaCandidateOutcome

**Syntax:**
```rs
pub struct MoaCandidateOutcome {
    pub idx: usize,
    pub temperature: Option<f32>,
    pub tool_name: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub schema_ok: Option<bool>,
    pub size_est: Option<usize>,
    pub discard_reason: Option<String>,
    pub changes_count: Option<usize>,
    pub paths: Vec<String>,
}
```

**Description:**
Represents the analysis results and metadata for a single candidate outcome in the Multi-Agent Self-Modification (Moa) process. It aggregates validation states, execution parameters, and modification details to determine if a candidate is viable.

**Parameters:**
- `idx` — The zero-based index of this candidate within the result set.
- `temperature` — The sampling temperature used for generation; indicates stochasticity level.
- `tool_name` — The name of the tool invoked, if one was selected by the agent.
- `tool_calls` — A list of specific tool call requests generated in this outcome.
- `schema_ok` — Indicates whether the output schema validation passed (true) or failed (false).
- `size_est` — An estimated size metric for the resulting change set.
- `discard_reason` — The reason why a candidate might be discarded, with possible values: `no_toolcall`, `invalid_tool_count`, `wrong_tool`, or `schema_invalid`.
- `changes_count` — The number of changes proposed in this outcome's modification plan.
- `paths` — A list of file paths affected by the proposed changes.

**Returns:**
N/A (This is a struct definition, not a function).

**Example:**
```rs
// Creating an instance representing a discarded candidate due to invalid schema
let bad_outcome = MoaCandidateOutcome {
    idx: 2,
    temperature: Some(0.7),
    tool_name: None,
    tool_calls: Vec::new(),
    schema_ok: Some(false),
    size_est: None,
    discard_reason: Some("schema_invalid".to_string()),
    changes_count: Some(0),
    paths: Vec::new(),
};

// Creating a valid outcome with active tool calls
let good_outcome = MoaCandidateOutcome {
    idx: 3,
    temperature: Some(0.5),
    tool_name: Some("update_file".to_string()),
    tool_calls: vec![ToolCall::new("update_file", "path/to/main.rs")],
    schema_ok: Some(true),
    size_est: Some(128),
    discard_reason: None,
    changes_count: Some(5),
    paths: vec!["src/app_core/mod.rs".to_string()],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [selfmod_plan_tool_schema](selfmod_plan_tool_schema.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [extract_tool_calls_from_chat_response](extract_tool_calls_from_chat_response.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
