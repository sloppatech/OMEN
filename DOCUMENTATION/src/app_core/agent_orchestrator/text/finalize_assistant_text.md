## finalize_assistant_text

**Syntax:**
```rs
pub(super) fn finalize_assistant_text(
    assistant_accum: &str,
    content: &Option<String>,
    stop_reason: Option<&str>,
    context_length: usize,
) -> (String, bool)
```

**Description:**
Processes and cleans assistant output by stripping reasoning tags and generating fallback messages if no visible text remains after processing.

**Parameters:**
- `assistant_accum` — The accumulated string of previously generated text.
- `content` — An optional new content chunk to use if the accumulator is empty.
- `stop_reason` — The reason generation ceased, used for formatting fallback messages.
- `context_length` — The current total length of the context window.

**Returns:**
A tuple containing the processed string and a boolean flag indicating whether a fallback/special message was generated.

**Example:**
```rs
let (text, is_fallback) = finalize_assistant_text(
    "<think>Processing...</think>",
    &None,
    Some("stop"),
    1024
);
// text contains the formatted reasoning excerpt; is_fallback is true.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strip_think_tags](strip_think_tags.md)
- [extract_last_think_block](extract_last_think_block.md)
- [empty_assistant_fallback_text](empty_assistant_fallback_text.md)
<!-- OMEN:SEE_ALSO:END -->
