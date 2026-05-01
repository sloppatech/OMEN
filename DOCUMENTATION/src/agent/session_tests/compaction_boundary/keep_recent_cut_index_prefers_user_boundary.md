## keep_recent_cut_index_prefers_user_boundary

**Syntax:**
```rs
fn keep_recent_cut_index_prefers_user_boundary()
```

**Description:**
This test function verifies that `keep_recent_cut_index` correctly prioritizes the user's last turn boundary when calculating a cut index for session compaction. It ensures the resulting cut point aligns with the start of the most recent user message to preserve context integrity.

**Example:**
```rs
fn keep_recent_cut_index_prefers_user_boundary() {
    let mut s = make_session();
    // Setup history with 5 messages (system, user1, assistant1, user2, assistant2)
    s.history = vec![...]; 

    // Calculate tokens for the last turn (user2 + assistant2)
    let t_user2 = Session::estimate_message_tokens(&s.history[3]);
    let t_assistant2 = Session::estimate_message_tokens(&s.history[4]);
    
    // Determine how many tokens to keep recently
    let keep_recent = (t_user2 + t_assistant2).saturating_sub(1);

    // Verify cut index lands on the start of user2 (index 3)
    let cut = s.keep_recent_cut_index(keep_recent, 1);
    assert_eq!(cut, 3);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [make_session](make_session.md)
- [records_file_activity_deduped](records_file_activity_deduped.md)
- [strip_context_boundary_removes_block](strip_context_boundary_removes_block.md)
<!-- OMEN:SEE_ALSO:END -->
