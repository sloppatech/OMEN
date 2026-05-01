## set_vectordb

**Syntax:**
```rs
pub fn set_vectordb(&mut self, vdb: Arc<VectorDb>)
```

**Description:**
Associates a new `VectorDb` instance with the current object by storing it within an optional container. This method replaces any previously stored database reference with the provided one wrapped in an `Arc`.

**Parameters:**
- `vdb` — The shared pointer (`Arc<VectorDb>`) to the vector database instance that should be set as the active database.

**Returns:**
This function returns no value (void).

**Example:**
```rs
let db = Arc::new(VectorDb::new());
archon.set_vectordb(db);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonManager](ArchonManager.md)
- [new](new.md)
- [run](run.md)
- [dispatch](dispatch.md)
- [storage](storage.md)
- [command_bus](command_bus.md)
<!-- OMEN:SEE_ALSO:END -->
