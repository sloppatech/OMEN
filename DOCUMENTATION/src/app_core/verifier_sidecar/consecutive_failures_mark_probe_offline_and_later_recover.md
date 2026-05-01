## consecutive_failures_mark_probe_offline_and_later_recover

**Syntax:**
```rs
fn consecutive_failures_mark_probe_offline_and_later_recover()
```

**Description:**
Demonstrates the state machine logic for monitoring a probe, showing how repeated failures transition the status to offline and how subsequent successes trigger recovery back to an online state.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
fn consecutive_failures_mark_probe_offline_and_later_recover() {
    let mut state = ProbeMonitorState {
        online: true,
        consecutive_failures: 0,
    };

    // Simulate three failures leading to offline status
    assert_eq!(
        apply_probe_result(&mut state, false, 3),
        ProbeTransition::None
    );
    assert_eq!(
        apply_probe_result(&mut state, false, 3),
        ProbeTransition::None
    );
    assert_eq!(
        apply_probe_result(&mut state, false, 3),
        ProbeTransition::Offline { consecutive_failures: 3 }
    );

    // Verify offline state
    assert_eq!(state, ProbeMonitorState { online: false, consecutive_failures: 3 });

    // Simulate recovery upon success
    assert_eq!(
        apply_probe_result(&mut state, true, 3),
        ProbeTransition::Online
    );

    // Verify recovered state
    assert_eq!(state, ProbeMonitorState { online: true, consecutive_failures: 0 });
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ProbeMonitorState](ProbeMonitorState.md)
- [ProbeTransition](ProbeTransition.md)
- [apply_probe_result](apply_probe_result.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
<!-- OMEN:SEE_ALSO:END -->
