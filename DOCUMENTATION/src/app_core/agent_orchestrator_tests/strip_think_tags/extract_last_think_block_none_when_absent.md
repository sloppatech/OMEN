## extract_last_think_block_none_when_absent

**Syntax:**
```rs
fn extract_last_think_block_none_when_absent()
```

**Description:**
Verifies that `extract_last_think_block` returns `None` when processing input without any think block delimiters.

**Example:**
```rs
fn extract_last_think_block_none_when_absent() {
    assert_eq!(extract_last_think_block("plain text"), None);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_last_think_block_single](extract_last_think_block_single.md)
- [extract_last_think_block_multiple_returns_last](extract_last_think_block_multiple_returns_last.md)
- [extract_last_think_block_none_when_unclosed](extract_last_think_block_none_when_unclosed.md)
- [finalize_think_only_shows_excerpt](finalize_think_only_shows_excerpt.md)
- [finalize_length_stop_reason_gives_actionable_message](finalize_length_stop_reason_gives_actionable_message.md)
- [strips_single_think_block](strips_single_think_block.md)
- [strips_multiple_think_blocks](strips_multiple_think_blocks.md)
- [passthrough_when_no_think_tags](passthrough_when_no_think_tags.md)
<!-- OMEN:SEE_ALSO:END -->
