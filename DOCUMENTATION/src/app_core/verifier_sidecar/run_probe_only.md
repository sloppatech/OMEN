## run_probe_only

**Syntax:**
```rs
async fn run_probe_only(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
)
```

**Description:**
Initiates a verification probe using the provided endpoint and configuration details without timing measurements. This function delegates the actual work to an internal helper function.

**Parameters:**
- `endpoint` — The specific verifier endpoint to be used for polling.
- `event_bus` — An atomic reference count managed event bus used for publishing events during the probe lifecycle.
- `url` — The target URL that needs to be verified and monitored.
- `http` — A configured HTTP client instance (reqwest::Client) used to make network requests.

**Returns:**
This function returns a future, which resolves when the underlying polling process completes or fails.

**Example:**
```rs
// Example usage involves calling this async function with initialized dependencies.
run_probe_only(
    verifier_endpoint, 
    event_bus, 
    target_url, 
    http_client
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [probe_health](probe_health.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
- [wait_for_probe_ready](wait_for_probe_ready.md)
<!-- OMEN:SEE_ALSO:END -->
