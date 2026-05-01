## ProbeMonitorState

**Syntax:**
```rs
struct ProbeMonitorState {
    online: bool,
    consecutive_failures: u32,
}
```

**Description:**
A structure used to track the operational state and failure count of a monitored probe.

**Parameters:**
None

**Returns:**
N/A

**Example:**
```rs
var monitorState := ProbeMonitorState{online: True, consecutive_failures: 0};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
- [run_probe_only](run_probe_only.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
<!-- OMEN:SEE_ALSO:END -->
