## format_moa_selection

**Syntax:**
```rs
pub fn format_moa_selection(r: &MoaSelectionReport) -> String
```

**Description:**
Formats a human-readable summary string describing the outcome of an MOA (Model Output Analysis) selection process, including candidate metrics and discard reasons.

**Parameters:**
- `r` — A reference to the `MoaSelectionReport` struct containing selection details such as indices, temperatures, size estimates, and various discard flags.

**Returns:**
A formatted string summarizing the selected index (1-based), total candidates, temperature status, estimated size, and detailed reasons for discarding other candidates (e.g., no toolcall, invalid count, wrong tool, schema invalid).

**Example:**
```rs
// Output: "selected 2/5 (temp=0.75; size_est=128; discarded: no_toolcall=false, invalid_tool_count=true, wrong_tool=false, schema_invalid=false)"
let report = MoaSelectionReport { ... };
let summary = format_moa_selection(&report);
```
