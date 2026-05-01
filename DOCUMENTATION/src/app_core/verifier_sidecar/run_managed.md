## run_managed

**Syntax:**
```rs
async fn run_managed(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
    cmd: Vec<String>,
)
```

**Description:**
This function manages the lifecycle of an external verifier sidecar process. It handles spawning the subprocess, monitoring its startup health, and continuously tracking its operational status by emitting system events.

**Parameters:**
- `endpoint` — Configuration details for the verifier model used in the sidecar.
- `event_bus` — The global event bus used to publish state changes (e.g., starting/stopping).
- `url` — The URL endpoint required for health checks during startup validation.
- `http` — An initialized HTTP client used for performing external health probes.
- `cmd` — A vector containing the command and its arguments necessary to execute the sidecar process.

**Example:**
```rs
// Assuming 'bus' is an initialized Arc<EventBus>
run_managed(
    endpoint, 
    bus.clone(), 
    "http://localhost:8080".to_string(), 
    reqwest::Client::new(), 
    vec!["/path/to/verifier".to_string(), "arg1".to_string()]
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [probe_health](probe_health.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [run_probe_only](run_probe_only.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
- [wait_for_probe_ready](wait_for_probe_ready.md)
<!-- OMEN:SEE_ALSO:END -->
