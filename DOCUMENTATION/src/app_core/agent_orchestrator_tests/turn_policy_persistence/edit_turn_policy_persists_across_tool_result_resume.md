## edit_turn_policy_persists_across_tool_result_resume

**Syntax:**
```rs
async fn edit_turn_policy_persists_across_tool_result_resume()
```

**Description:**
Tests that the agent's internal turn policy settings, specifically related to editing capabilities (`edit_turn_policy`), persist correctly when the operational context shifts from processing initial user input (Kickoff::UserInput) to continuing based on a tool execution result (Kickoff::ToolResult).

**Example:**
```rs
// Simulates an agent workflow where the policy is set during user interaction, 
// and then successfully maintained while handling subsequent tool outputs.
edit_turn_policy_persists_across_tool_result_resume().await;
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
