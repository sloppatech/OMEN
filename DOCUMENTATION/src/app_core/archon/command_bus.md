## command_bus

**Syntax:**
```rs
pub fn command_bus(&self) -> Arc<crate::app_core::bus_commands::CommandBus>
```

**Description:**
Returns a shared reference (Arc) to the internal `CommandBus` instance managed by the application registry. This allows multiple components to access and dispatch commands concurrently without data races.

**Parameters:**
- None

**Returns:**
An `Arc<CommandBus>` providing thread-safe, clone-on-demand access to the command routing infrastructure.

**Example:**
```rs
let bus = app.core.command_bus();
// Use 'bus' to dispatch commands across the system
bus.dispatch(SomeCommand { ... });
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonManager](ArchonManager.md)
- [new](new.md)
- [set_vectordb](set_vectordb.md)
- [run](run.md)
- [dispatch](dispatch.md)
- [storage](storage.md)
<!-- OMEN:SEE_ALSO:END -->
