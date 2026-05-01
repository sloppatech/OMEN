## VerifierSidecarStatus

**Syntax:**
```rs
pub enum VerifierSidecarStatus {
    NotConfigured,
    Starting,
    Online { model: String },
    Offline { reason: String },
}
```

**Description:**
Defines the current operational state of a verifier sidecar component. This enumeration tracks whether the service is initialized, running correctly, or encountering an issue.

**Parameters:**
(N/A - Enum Type)

**Returns:**
(N/A - Enum Type)

**Example:**
```rs
let status = VerifierSidecarStatus::Online { model: "ModelX".to_string() };
if let VerifierSidecarStatus::Offline { reason } = current_status {
    // Handle failure based on the provided reason string.
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [run](run.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
- [run_probe_only](run_probe_only.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
- [wait_for_probe_ready](wait_for_probe_ready.md)
<!-- OMEN:SEE_ALSO:END -->
