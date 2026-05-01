## finalize_length_stop_reason_gives_actionable_message

**Syntax:**
```rs
fn finalize_length_stop_reason_gives_actionable_message()
```

**Description:**
Unit test verifying that `finalize_assistant_text` correctly triggers a fallback when truncated by a length limit. It confirms the output message includes a clear context limit warning along with the requested and maximum token counts.

**Example:**
```rs
let (msg, used_fallback) = finalize_assistant_text("", &None, Some("length"), 4096);
assert!(used_fallback);
assert!(msg.contains("context limit reached"));
assert!(msg.contains("4096t"));
assert!(msg.contains("16384"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_last_think_block_single](extract_last_think_block_single.md)
- [extract_last_think_block_multiple_returns_last](extract_last_think_block_multiple_returns_last.md)
- [extract_last_think_block_none_when_absent](extract_last_think_block_none_when_absent.md)
- [extract_last_think_block_none_when_unclosed](extract_last_think_block_none_when_unclosed.md)
- [finalize_think_only_shows_excerpt](finalize_think_only_shows_excerpt.md)
- [strips_single_think_block](strips_single_think_block.md)
- [strips_multiple_think_blocks](strips_multiple_think_blocks.md)
- [passthrough_when_no_think_tags](passthrough_when_no_think_tags.md)
<!-- OMEN:SEE_ALSO:END -->
