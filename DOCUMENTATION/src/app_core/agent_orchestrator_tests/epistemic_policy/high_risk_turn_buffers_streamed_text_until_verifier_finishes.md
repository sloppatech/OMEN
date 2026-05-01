## high_risk_turn_buffers_streamed_text_until_verifier_finishes

**Syntax:**
```rs
async fn high_risk_turn_buffers_streamed_text_until_verifier_finishes()
```

**Description:**
Simulates a complex, high-risk conversational turn to test the system's ability to correctly buffer streamed LLM output. It verifies that message completion events are logged only after the system verifier has finished its checks.

**Example:**
```rs
// Executes the full simulation and asserts on event sequence integrity.
high_risk_turn_buffers_streamed_text_until_verifier_finishes().await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ChunkingEpistemicLlm](ChunkingEpistemicLlm.md)
- [new](new_2.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [make_session](make_session.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
<!-- OMEN:SEE_ALSO:END -->
