## edit_turn_policy_persists_across_tool_batch_resume

**Syntax:**
```rs
async fn edit_turn_policy_persists_across_tool_batch_resume()
```

**Description:**
This function simulates a conversational flow to ensure that the system's turn policy, specifically for editing context or policies, correctly persists across multiple turns, including those initiated by tool batch results. It verifies that internal state changes made during an initial user input remain active when subsequent tool calls are processed.

**Parameters:**
(N/A - This function represents a self-contained test scenario.)

**Returns:**
(N/A)

**Example:**
```rs
// Executes the full sequence: User Input -> Tool Batch Results, 
// verifying policy persistence at each step.
await edit_turn_policy_persists_across_tool_batch_resume();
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
