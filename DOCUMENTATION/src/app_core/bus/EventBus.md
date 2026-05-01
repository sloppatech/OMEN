## EventBus

**Syntax:**
```rs
pub struct EventBus {
    sender: broadcast::Sender<AppEvent>,
}
```

**Description:**
Represents the core event bus responsible for broadcasting `AppEvent` messages to all registered listeners within the application. It encapsulates a single `broadcast::Sender` to facilitate one-to-many communication without requiring direct access to receivers in this struct.

**Parameters:**
None (Struct definition only).

**Returns:**
N/A (Struct constructor required, not shown here).

**Example:**
```rs
// Assuming the sender is initialized elsewhere via a new() method:
let bus = EventBus::new(); // hypothetical constructor
bus.sender.broadcast(AppEvent::UserLogin).unwrap_or(());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [publish](publish.md)
- [subscribe](subscribe.md)
<!-- OMEN:SEE_ALSO:END -->
