## Candidate

**Syntax:**
```rs
struct Candidate {
    idx: usize,
    temp: Option<f32>,
    call: ToolCall,
    size_est: usize,
    schema_ok: bool,
}
```

**Description:**
Represents a candidate solution within the self-modifying multi-agent framework, storing its identifier, optional temperature parameter, associated tool invocation, estimated resource usage, and schema validation status.

**Parameters:**
- `idx` — The unique index identifying this candidate instance.
- `temp` — An optional f32 value representing the sampling temperature; used to control randomness in selection (None implies default behavior).
- `call` — The specific `ToolCall` action associated with this candidate.
- `size_est` — An estimated size (in bytes or units) required for processing this candidate.
- `schema_ok` — A boolean flag indicating whether the candidate's data conforms to the expected schema (`true` if valid).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
