## probe_health

**Syntax:**
```rs
async fn probe_health(http: &reqwest::Client, url: &str) -> bool
```

**Description:**
Asynchronously checks the operational status of a given URL using an HTTP client. It returns `true` if the request successfully receives a successful HTTP status code (2xx range).

**Parameters:**
- `http` — The pre-configured `reqwest::Client` used to execute the network request.
- `url` — The target endpoint string (`&str`) that needs health checking.

**Returns:**
A boolean value indicating whether the HTTP status code received was successful (true) or if an error occurred/status was unsuccessful (false).

**Example:**
```rs
// Assuming 'http_client' is a configured reqwest::Client instance
let is_healthy = probe_health(&http_client, "https://api.example.com/health").await;
if is_healthy {
    println!("Service is operational.");
} else {
    eprintln!("Health check failed.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [publish_sidecar_output](publish_sidecar_output.md)
- [spawn_output_forwarder](spawn_output_forwarder.md)
- [run_managed](run_managed.md)
- [run_probe_only](run_probe_only.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
- [wait_for_probe_ready](wait_for_probe_ready.md)
<!-- OMEN:SEE_ALSO:END -->
