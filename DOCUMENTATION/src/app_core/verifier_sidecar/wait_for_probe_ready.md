## wait_for_probe_ready

**Syntax:**
```rs
async fn wait_for_probe_ready(
    http: &reqwest::Client,
    url: &str,
    startup_attempts: u32,
    startup_poll_interval: Duration,
) -> bool
```

**Description:**
Asynchronously polls a specified URL using the provided HTTP client for a set number of attempts with a defined interval. It returns `true` if the probe successfully responds within the allotted time.

**Parameters:**
- `http` — The initialized `reqwest::Client` used to make outgoing HTTP requests.
- `url` — The target URL string that needs to be polled for readiness.
- `startup_attempts` — The maximum number of times to attempt checking the probe status.
- `startup_poll_interval` — The duration to wait between each polling attempt.

**Returns:**
Returns `true` if the probe was successfully ready at any point during the attempts, otherwise returns `false`.

**Example:**
```rs
let client = reqwest::Client::new();
if await wait_for_probe_ready(&client, "http://localhost:8080/health", 5, Duration::from_secs(2)).await {
    // Service is ready
} else {
    // Failed to connect after multiple attempts
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [probe_health](probe_health.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
- [run_probe_only](run_probe_only.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
<!-- OMEN:SEE_ALSO:END -->
