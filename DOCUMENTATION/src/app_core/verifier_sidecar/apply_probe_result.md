## apply_probe_result

**Syntax:**
```rs
fn apply_probe_result(state: &mut ProbeMonitorState, healthy: bool, failure_threshold: u32) -> ProbeTransition
```

**Description:**
Applies a new probe result to the monitor state and determines if a significant transition (Online or Offline) has occurred. This function manages state changes based on health status and accumulated failures.

**Parameters:**
- `state` — A mutable reference to the current monitoring state, updated by this function.
- `healthy` — A boolean indicating whether the probe check passed (`true`) or failed (`false`).
- `failure_threshold` — The count of consecutive failures required for the monitor to transition from Online to Offline.

**Returns:**
A `ProbeTransition` enum value detailing the resulting state change (e.g., `Online`, `Offline`, or `None`).

**Example:**
```rs
// Assuming initial state is online and threshold is 3
let mut state = ProbeMonitorState { /* ... */ };
let transition = apply_probe_result(&mut state, false, 3); // Failure 1: None
let transition = apply_probe_result(&mut state, false, 3); // Failure 2: None
let transition = apply_probe_result(&mut state, false, 3); // Failure 3: Offline
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ProbeMonitorState](ProbeMonitorState.md)
- [ProbeTransition](ProbeTransition.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
<!-- OMEN:SEE_ALSO:END -->
