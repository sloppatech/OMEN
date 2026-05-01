## empty_assistant_fallback_text

**Syntax:**
```rs
fn empty_assistant_fallback_text(stop_reason: Option<&str>, context_length: usize) -> String
```

**Description:**
Generates a standardized diagnostic message when an LLM completes a turn without producing assistant text.

**Parameters:**
- `stop_reason` — An optional string representing the reason for generation termination (e.g., "length").
- `context_length` — The current number of tokens used in the context window.

**Returns:**
A formatted `String` containing an internal diagnostic note and recommended corrective actions.

**Example:**
```rs
let note = empty_assistant_fallback_text(Some("length"), 8192);
// Returns: "OMEN internal note: context limit reached (finish_reason=length, budget=8192t)..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strip_think_tags](strip_think_tags.md)
- [extract_last_think_block](extract_last_think_block.md)
- [finalize_assistant_text](finalize_assistant_text.md)
<!-- OMEN:SEE_ALSO:END -->
