## extract_last_think_block

**Syntax:**
```rs
pub(super) fn extract_last_think_block(content: &str) -> Option<String>
```

**Description:**
Parses a string to locate and return the content contained within the final pair of `<think>` and `</think>` tags.

**Parameters:**
- `content` — The input string to be searched for thought blocks.

**Returns:**
An `Option<String>` containing the trimmed, non-empty text of the last identified block, or `None` if no valid blocks are found.

**Example:**
```rs
let input = "<think>First block</think> <think> Last block </think>";
let result = extract_last_think_block(input); 
assert_eq!(result, Some("Last block".to_string()));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strip_think_tags](strip_think_tags.md)
- [finalize_assistant_text](finalize_assistant_text.md)
- [empty_assistant_fallback_text](empty_assistant_fallback_text.md)
<!-- OMEN:SEE_ALSO:END -->
