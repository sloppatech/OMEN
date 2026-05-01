## summarize_changes

**Syntax:**
```rs
fn summarize_changes(args: &Value) -> (usize, Vec<String>)
```

**Description:**
Extracts and normalizes a sorted list of unique file paths from the `changes` array in the provided arguments. It limits the returned path collection to the first eight entries, returning the total change count and the processed path vector.

**Parameters:**
- `args` — A reference to an argument container (`Value`) expected to contain a `changes` key holding an array of objects with string `path` fields.

**Returns:**
A tuple containing:
1. The total number of items in the original `changes` array (or 0 if invalid).
2. A vector of up to eight unique, sorted file paths as strings.

**Example:**
```rs
// Assuming 'args' contains valid change data
let (count, summary_paths) = summarize_changes(&args);
// count: total number of changes detected
// summary_paths: ["src/main.rs", "src/utils/mod.rs"] (sorted and unique, max 8)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [MoaCandidateOutcome](MoaCandidateOutcome.md)
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [selfmod_plan_tool_schema](selfmod_plan_tool_schema.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [extract_tool_calls_from_chat_response](extract_tool_calls_from_chat_response.md)
- [estimate_change_size](estimate_change_size.md)
<!-- OMEN:SEE_ALSO:END -->
