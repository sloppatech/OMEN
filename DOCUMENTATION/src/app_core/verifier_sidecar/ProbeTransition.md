## ProbeTransition

**Syntax:**
```rs
enum ProbeTransition {
    None,
    Online,
    Offline { consecutive_failures: u32 },
}
```

**Description:**
Defines the current operational state or transition status of a service probe. This enum tracks whether the service is active, inactive, or undergoing failure detection.

**Parameters:**
N/A (This is an enumeration type.)

**Returns:**
N/A

**Example:**
```rs
let state = ProbeTransition::Online; // Service is currently healthy and operational.

// Or, tracking failures:
let failed_state = ProbeTransition::Offline { consecutive_failures: 5 };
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
