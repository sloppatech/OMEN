## triggered_turn_publishes_epistemic_events_and_injects_policy_prompt

**Syntax:**
```rs
async fn triggered_turn_publishes_epistemic_events_and_injects_policy_prompt()
```

**Description:**
This integration test simulates a user turn involving conspiratorial content to verify that the agent orchestration system correctly publishes epistemic events and injects policy prompts. It asserts that both a belief challenge and an epistemic risk detection (specifically draft drift) are successfully published to the event bus.

**Example:**
```rs
// This function is typically called by test runner infrastructure:
await triggered_turn_publishes_epistemic_events_and_injects_policy_prompt(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [make_session](make_session.md)
- [LlmSnapshot](LlmSnapshot.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
