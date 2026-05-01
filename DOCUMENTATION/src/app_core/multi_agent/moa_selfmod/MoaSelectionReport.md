## MoaSelectionReport

**Syntax:**
```rs
pub struct MoaSelectionReport {
    pub candidate_count: usize,
    pub selected_index: usize,
    pub selected_size_est: usize,
    pub selected_temperature: Option<f32>,
    pub discarded_no_toolcall: usize,
    pub discarded_wrong_tool: usize,
    pub discarded_schema_invalid: usize,
}
```

**Description:**
Represents the outcome and metrics of a multi-agent selection process, including the chosen candidate's index, estimated size, temperature setting, and counts for various discard reasons.

**Parameters:**
- `candidate_count` — Total number of candidates considered during the selection phase.
- `selected_index` — The zero-based index of the candidate that was selected.
- `selected_size_est` — Estimated size (e.g., token count) of the selected candidate.
- `selected_temperature` — Optional temperature parameter used for the selection or generation logic.
- `discarded_no_toolcall` — Count of candidates discarded because they failed to include a tool call.
- `discarded_wrong_tool` — Count of candidates discarded due to using an incorrect or unsupported tool.
- `discarded_schema_invalid` — Count of candidates discarded because their schema was invalid.

**Returns:**
None (this is a struct definition).

**Example:**
```rs
let report = MoaSelectionReport {
    candidate_count: 5,
    selected_index: 2,
    selected_size_est: 1024,
    selected_temperature: Some(0.7),
    discarded_no_toolcall: 1,
    discarded_wrong_tool: 0,
    discarded_schema_invalid: 2,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
