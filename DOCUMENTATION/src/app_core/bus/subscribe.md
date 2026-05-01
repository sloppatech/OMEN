## subscribe

**Syntax:**
```rs
pub fn subscribe(&self) -> broadcast::Receiver<AppEvent>;
```

**Description:**
Creates and returns a new receiver for the event bus, allowing components to listen for `AppEvent` notifications. This method must be called on an existing bus instance to establish a subscription channel.

**Parameters:**
- None

**Returns:**
A `broadcast::Receiver<AppEvent>` that can be used by consumers to receive events published through the bus.

**Example:**
```rs
// Retrieve a receiver from the bus instance
let mut event_receiver = app_bus.subscribe();

// Consume events in a loop or separate task
while let Ok(event) = event_receiver.recv() {
    handle_event(event);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EventBus](EventBus.md)
- [new](new.md)
- [publish](publish.md)
<!-- OMEN:SEE_ALSO:END -->
