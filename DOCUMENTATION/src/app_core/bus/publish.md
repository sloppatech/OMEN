## publish

**Syntax:**
```rs
pub fn publish(&self, event: AppEvent) -> Result<usize, broadcast::error::SendError<AppEvent>>
```

**Description:**
Sends a single `AppEvent` to all active subscribers registered with the bus. Returns the number of subscribers who received the message or an error if no subscribers are present.

**Parameters:**
- `event` — The `AppEvent` instance to be broadcasted to listeners.

**Returns:**
A result containing the count of recipients (on success) or a `SendError` indicating why the event could not be delivered (e.g., all receivers dropped).

**Example:**
```rs
let bus = AppBus::new();
if let Ok(count) = bus.publish(AppEvent::UserLoggedIn { id: 123 }) {
    println!("Notified {} subscribers", count);
} else {
    eprintln!("Failed to send event");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EventBus](EventBus.md)
- [new](new.md)
- [subscribe](subscribe.md)
<!-- OMEN:SEE_ALSO:END -->
