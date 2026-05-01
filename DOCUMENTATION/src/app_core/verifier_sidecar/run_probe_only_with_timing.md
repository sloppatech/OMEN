## run_probe_only_with_timing

**Syntax:**
```rs
async fn run_probe_only_with_timing(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
    startup_attempts: u32,
    startup_poll_interval: Duration,
    monitor_poll_interval: Duration,
    failure_threshold: u32,
)
```

**Description:**
Initializes and continuously monitors a verifier endpoint by first attempting to verify its readiness using specified polling parameters.

**Parameters:**
- `endpoint` — The configuration details for the verifier endpoint being monitored.
- `event_bus` — An asynchronous event bus used to publish system state changes (e.g., online/offline status).
- `url` — The full URL string of the endpoint to be probed.
- `http` — A configured HTTP client used for making network requests during probing.
- `startup_attempts` — The maximum number of attempts to poll the endpoint during startup initialization.
- `startup_poll_interval` — The duration to wait between startup polling attempts.
- `monitor_poll_interval` — The recurring interval (duration) for monitoring the endpoint's health after startup.
- `failure_threshold` — The maximum number of consecutive failures allowed before declaring the verifier offline.

**Example:**
```rs
// Example call to start monitoring a new service endpoint
run_probe_only_with_timing(
    endpoint, 
    event_bus, 
    "http://localhost:8080/health".to_string(), 
    client, 
    5, 
    Duration::from_secs(2), 
    Duration::from_secs(10), 
    3
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wait_for_probe_ready](wait_for_probe_ready.md)
- [monitor_probe_endpoint](monitor_probe_endpoint.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
<!-- OMEN:SEE_ALSO:END -->
