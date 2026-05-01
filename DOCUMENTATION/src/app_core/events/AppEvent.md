## AppEvent

**Syntax:**
```rs
pub enum AppEvent {
    System(SystemEvent),
    Domain(DomainEvent),
    UI(UIEvent),
}
```

**Description:**
Defines the root event type for the application core, categorizing incoming events by their source layer. This enumeration ensures type-safe handling of interactions across system, business logic, and presentation tiers.

**Example:**
```rs
// Constructing an event variant
let event = AppEvent::Domain(DomainEvent::UserUpdated);

// Handling via pattern matching
match event {
    AppEvent::UI(e) => process_ui_event(e),
    _ => log_unknown(event),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SystemEvent](SystemEvent.md)
- [DomainEvent](DomainEvent.md)
- [UIEvent](UIEvent.md)
- [category](category.md)
- [serialize](serialize.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
