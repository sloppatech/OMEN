## publish_epistemic_events

**Syntax:**
```rs
fn publish_epistemic_events(
    event_bus: &Arc<EventBus>,
    session_id: &str,
    signals: &crate::app_core::epistemic_policy::EpistemicSignals,
    outcome: &PolicyOutcome,
    deescalation_window_turns: usize,
)
```

**Description:**
Publishes a series of domain events to the event bus based on the policy outcome and detected epistemic risks within a session. This ensures that other components are notified of critical state changes, such as challenges or verification requests.

**Parameters:**
- `event_bus` — The central message bus used for publishing all system events.
- `session_id` — A unique identifier string associated with the current interaction session.
- `signals` — Contains the specific epistemic signals that contributed to the final policy outcome.
- `outcome` — The resulting policy decision (e.g., Proceed, Challenge, RefuseValidation) determining which events are published.
- `deescalation_window_turns` — The remaining number of turns allowed if the session enters a deescalation mode.

**Example:**
```rs
// Publish an event when a belief challenge is issued based on signals and outcome
publish_epistemic_events(
    &event_bus, 
    session_id, 
    signals, 
    &PolicyOutcome::Challenge { reason: "..." }, 
    10
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_selfmod_gating_to_allowlist](apply_selfmod_gating_to_allowlist.md)
- [Kickoff](Kickoff.md)
- [run](run.md)
- [stream_until_pause](stream_until_pause.md)
<!-- OMEN:SEE_ALSO:END -->
