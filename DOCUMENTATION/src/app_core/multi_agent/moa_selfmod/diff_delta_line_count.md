## diff_delta_line_count

**Syntax:**
```rs
fn diff_delta_line_count(diff: &str) -> usize
```

**Description:**
Calculates the total number of lines in a unified diff string that represent actual content changes. It counts lines starting with `+` or `-` while excluding the file header markers (`+++` and `---`).

**Parameters:**
- `diff` — A string slice containing a unified diff output to be analyzed.

**Returns:**
The count of lines representing added or removed content as a `usize`.

**Example:**
```rs
let diff = "+line added\n+++ new_file.txt\n-line removed";
let count = diff_delta_line_count(diff); // Returns 2
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [estimate_change_size](estimate_change_size.md)
<!-- OMEN:SEE_ALSO:END -->
