## edit_turn_policy_persists_across_continue_resume

**Syntax:**
```rs
async fn edit_turn_policy_persists_across_continue_resume() -> ()
```

**Description:**
This test verifies that policy modifications, such as edits to the turn policy made during an initial user input session, are correctly persisted and maintained when the agent workflow resumes or continues.

**Example:**
```rs
// Simulates starting a session with input, then running 'continue' 
// to confirm policy changes persist across turns.
await edit_turn_policy_persists_across_continue_resume();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [make_session](make_session.md)
- [assert_edit_turn_policy](assert_edit_turn_policy.md)
<!-- OMEN:SEE_ALSO:END -->
