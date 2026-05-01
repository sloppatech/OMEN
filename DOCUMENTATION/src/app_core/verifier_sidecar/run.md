## run

**Syntax:**
```rs
run(endpoint: VerifierEndpoint, event_bus: Arc<EventBus>)
```

**Description:**
Initializes and runs the verifier sidecar process based on the provided endpoint configuration. It checks for a defined spawn command; if present, it manages that process; otherwise, it performs a simple health probe.

**Parameters:**
- `endpoint` — The configuration containing necessary details (host, port, potential command) for the verifier service.
- `event_bus` — An asynchronous event bus used to communicate status updates and events from the running sidecar.

**Returns:**
None (The function is `async` and handles its logic internally).

**Example:**
```rs
// Assuming setup completes successfully:
run(verifier_config, shared_event_bus).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [run_managed](run_managed.md)
- [run_probe_only](run_probe_only.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
- [wait_for_probe_ready](wait_for_probe_ready.md)
<!-- OMEN:SEE_ALSO:END -->
