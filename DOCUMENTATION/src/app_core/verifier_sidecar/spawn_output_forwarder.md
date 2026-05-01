## spawn_output_forwarder

**Syntax:**
```rs
fn spawn_output_forwarder(reader: impl tokio::io::AsyncRead + Unpin + Send + 'static, event_bus: Arc<EventBus>, stream: &'static str)
```

**Description:**
Spawns a background task that continuously reads lines from an asynchronous input source and publishes each line as an output event to the specified event bus.

**Parameters:**
- `reader` — An asynchronous reader (e.g., stdin or a pipe) whose lines will be consumed and forwarded.
- `event_bus` — The shared, thread-safe event bus used to publish the detected output events.
- `stream` — A static string identifier representing the source stream of the output data.

**Example:**
```rs
// Assuming 'my_reader' is an established AsyncRead source
spawn_output_forwarder(my_reader, event_bus, "container_stdout");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [publish_sidecar_output](publish_sidecar_output.md)
- [VerifierSidecarStatus](VerifierSidecarStatus.md)
- [run](run.md)
- [probe_health](probe_health.md)
- [run_managed](run_managed.md)
- [run_probe_only](run_probe_only.md)
- [run_probe_only_with_timing](run_probe_only_with_timing.md)
- [wait_for_probe_ready](wait_for_probe_ready.md)
<!-- OMEN:SEE_ALSO:END -->
