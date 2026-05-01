## wait_for_event

**Syntax:**
```rs
async fn wait_for_event<F>(rx: &mut tokio::sync::broadcast::Receiver<AppEvent>, timeout: Duration, mut f: F) -> AppEvent
where
    F: FnMut(&AppEvent) -> bool;
```

**Description:**
Asynchronously waits for an `AppEvent` from a broadcast receiver until a specified deadline is reached. It repeatedly polls the receiver with remaining time and returns the first event that satisfies the provided predicate function, panicking if no valid event arrives within the timeout.

**Parameters:**
- `rx` — A mutable reference to a `tokio::sync::broadcast::Receiver<AppEvent>` used to listen for incoming events.
- `timeout` — The maximum duration to wait before timing out and panicking.
- `f` — A closure that accepts an event reference and returns `true` if the event matches the desired criteria; polling continues until this function returns true or the timeout expires.

**Returns:**
The first `AppEvent` instance received from the channel for which the predicate function `f` returned `true`.

**Example:**
```rs
// Wait for an event where the type is "Start" within 5 seconds
let final_event = wait_for_event(&mut receiver, Duration::from_secs(5), |event| {
    matches!(event.type_id(), std::any::TypeId::of::<StartEvent>())
}).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tool_batch_autoexec_resumes_once_with_batched_results](tool_batch_autoexec_resumes_once_with_batched_results.md)
- [tool_batch_deny_resumes_with_cancelled_exchange](tool_batch_deny_resumes_with_cancelled_exchange.md)
<!-- OMEN:SEE_ALSO:END -->
