## new

**Syntax:**
```rs
pub fn new(capacity: usize) -> Self
```

**Description:**
Constructs a new Bus instance by initializing an internal broadcast channel with the specified message capacity. This function prepares the object for asynchronous message broadcasting.

**Parameters:**
- `capacity` — The maximum number of messages to buffer in the underlying broadcast channel before blocking senders.

**Returns:**
A fully initialized Bus instance containing the sender handle required for broadcasting data.

**Example:**
```rs
let bus = Bus::new(1024);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EventBus](EventBus.md)
- [publish](publish.md)
- [subscribe](subscribe.md)
<!-- OMEN:SEE_ALSO:END -->
