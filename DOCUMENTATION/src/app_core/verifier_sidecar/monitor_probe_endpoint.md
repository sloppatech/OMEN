## monitor_probe_endpoint

**Syntax:**
```rs
async fn monitor_probe_endpoint(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
    online: bool,
    monitor_poll_interval: Duration,
    failure_threshold: u32,
)
```

**Description:**
Continuously monitors the health of a specified endpoint using periodic HTTP checks and reports status changes via the event bus.

**Parameters:**
- `endpoint` — The identifying information for the service being monitored.
- `event_bus` — The global message bus used to publish system state changes (Online/Offline).
- `url` — The full URL path that will be periodically probed for health status.
- `http` — An initialized HTTP client used to perform the actual network checks.
- `online` — Initial boolean status indicating if the endpoint is assumed online at startup.
- `monitor_poll_interval` — How long (in duration) the function should wait between consecutive health check polls.
- `failure_threshold` — The number of consecutive failed checks required before the system declares the endpoint offline.

**Returns:**
(None - This function runs indefinitely in a loop.)

**Example:**
```rs
// monitor_probe_endpoint(
//     my_endpoint, 
//     event_bus, 
//     "http://localhost:8080/health".to_string(), 
//     reqwest::Client::new(), 
//     true, 
//     Duration::from_secs(10), 
//     3
// ).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [probe_health](probe_health.md)
- [ProbeMonitorState](ProbeMonitorState.md)
- [ProbeTransition](ProbeTransition.md)
- [apply_probe_result](apply_probe_result.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
<!-- OMEN:SEE_ALSO:END -->
