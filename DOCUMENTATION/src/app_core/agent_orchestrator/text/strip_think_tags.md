## strip_think_tags

**Syntax:**
```rs
pub(super) fn strip_think_tags(content: &str) -> String
```

**Description:**
Removes `<think>...</think>` blocks from the input text to prevent ephemeral reasoning output from consuming model context tokens.

**Parameters:**
- `content` — The input string containing potential reasoning tags.

**Returns:**
A new `String` with all identified think blocks removed and leading/trailing whitespace trimmed.

**Example:**
```rs
let raw_text = "Initial thought <think>Processing...</think>Final answer.";
let clean_text = strip_think_tags(raw_text);
assert_eq!(clean_text, "Initial thought Final answer.");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_last_think_block](extract_last_think_block.md)
- [finalize_assistant_text](finalize_assistant_text.md)
- [empty_assistant_fallback_text](empty_assistant_fallback_text.md)
<!-- OMEN:SEE_ALSO:END -->
