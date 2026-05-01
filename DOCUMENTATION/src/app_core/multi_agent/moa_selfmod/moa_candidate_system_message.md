## moa_candidate_system_message

**Syntax:**
```rs
fn moa_candidate_system_message(idx: usize, count: usize, query: &str) -> Message
```

**Description:**
Generates a system message instructing an agent that it is the `idx`-th candidate out of `count` for handling the same user request. The message enforces calling exactly one tool (`selfmod_plan`) and minimizing code diffs while solving the task.

**Parameters:**
- `idx` — Zero-based index of the current candidate (converted to 1-based in the message).
- `count` — Total number of candidates for this specific user request.
- `query` — The original user request string, trimmed of whitespace for inclusion.

**Returns:**
A `Message` object with `role` set to "system", containing the formatted instruction text and no tool calls.

**Example:**
```rs
let msg = moa_candidate_system_message(2, 5, "Refactor the parser");
// Resulting content: "[MOA] Candidate 3/5 for the SAME user request.\nReturn EXACTLY ONE tool call: selfmod_plan...\n\nUser request:\nRefactor the parser"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
