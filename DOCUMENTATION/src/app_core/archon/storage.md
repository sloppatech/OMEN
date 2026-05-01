## storage

**Syntax:**
```rs
pub fn storage(&self) -> Arc<dyn crate::app_core::interfaces::StorageRepo>
```

**Description:**
Returns a cloned reference to the application's storage repository interface from the registry.

**Returns:**
An `Arc` (Atomic Reference Counted pointer) wrapping the trait object that implements `StorageRepo`, allowing thread-safe access to storage operations throughout the application lifecycle.

**Example:**
```rs
// Retrieve storage repository for database operations
let storage = archon.storage();
storage.insert(key, value).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonManager](ArchonManager.md)
- [new](new.md)
- [set_vectordb](set_vectordb.md)
- [run](run.md)
- [dispatch](dispatch.md)
- [command_bus](command_bus.md)
<!-- OMEN:SEE_ALSO:END -->
