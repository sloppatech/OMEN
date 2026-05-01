## wait_for_event

**Syntax:**
```rs
async fn wait_for_event<F>(
    rx: &mut tokio::sync::broadcast::Receiver<AppEvent>,
    timeout: Duration,
    mut f: F,
) -> AppEvent
where
    F: FnMut(&AppEvent) -> bool;
```

**Description:**
Asynchronously waits for an `AppEvent` from the provided receiver within a specified time limit. It continues polling until the event predicate returns true or the timeout expires.

**Parameters:**
- `rx` — A mutable reference to the broadcast receiver listening for `AppEvent`.
- `timeout` — The maximum duration to wait before timing out and panicking.
- `f` — A closure that takes a reference to an `AppEvent`; if it returns true, the event is returned immediately.

**Returns:**
The first `AppEvent` where the predicate function `f` evaluates to `true`.

**Example:**
```rs
// Wait for a specific event type within 5 seconds
let result = wait_for_event(&mut rx, Duration::from_secs(5), |event| {
    matches!(event, AppEvent::DataReceived)
}).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tool_batch_persists_failed_tool_output_and_resumes](tool_batch_persists_failed_tool_output_and_resumes.md)
<!-- OMEN:SEE_ALSO:END -->
