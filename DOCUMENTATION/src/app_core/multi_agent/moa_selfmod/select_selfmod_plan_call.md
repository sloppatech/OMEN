## select_selfmod_plan_call

**Syntax:**
```rs
pub async fn select_selfmod_plan_call(
    llm: &dyn LlmProvider,
    session: &Arc<TokioMutex<Session>>,
    query: &str,
    tool_schemas: &[Value],
    config: &Config,
) -> Option<(ToolCall, MoaSelectionReport)>
```

**Description:**
Generates multiple candidate "selfmod_plan" tool calls from an LLM by varying sampling temperature and selects the optimal one based on configuration criteria (e.g., smallest change size or first valid schema). Returns `None` if fewer than two candidates are requested or no valid candidates are produced.

**Parameters:**
- `llm` — The language model provider used to generate candidate plans.
- `session` — An arc-wrapped, mutex-protected session containing the conversation history and context for LLM queries.
- `query` — The user query or instruction prompting the self-modification plan.
- `tool_schemas` — A slice of JSON values defining available tool schemas, specifically requiring a `selfmod_plan` schema.
- `config` — Application configuration defining candidate count, temperature steps, and selection strategy (e.g., "first_passing", "min_diff").

**Returns:**
An optional tuple containing the selected `ToolCall` and a `MoaSelectionReport`. The report details metadata such as total candidates generated, the index of the selected candidate, estimated change size, discarded reasons, and temperature used.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [Candidate](Candidate.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
