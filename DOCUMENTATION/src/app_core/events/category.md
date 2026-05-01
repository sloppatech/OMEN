## category

**Syntax:**
```rs
pub fn category(&self) -> &'static str
```

**Description:**
Returns a static string identifying the type of `AppEvent` instance, distinguishing between system, domain, and UI events.

**Parameters:**
None

**Example:**
```rs
// Determine if an event is related to the user interface
match event {
    AppEvent::UI(_) => println!("User action detected"),
    _ => println!("System or background event"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AppEvent](AppEvent.md)
- [SystemEvent](SystemEvent.md)
- [DomainEvent](DomainEvent.md)
- [UIEvent](UIEvent.md)
- [serialize](serialize.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
