## deserialize

**Syntax:**
```rs
fn deserialize<D: serde::Deserializer<'de>>(_deserializer: D) -> Result<Self, D::Error>
```

**Description:**
A placeholder deserialization implementation for `AppEvent` that explicitly rejects any attempt to deserialize the type. It is used to prevent invalid serialization formats or unsupported operations by returning a custom error.

**Parameters:**
- `_deserializer` — The source data provider implementing `serde::Deserializer`. This parameter is intentionally unused as the operation is rejected immediately.

**Returns:**
A `Result` containing an error indicating that "AppEvent deserialization not supported".

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SystemEvent](SystemEvent.md)
- [DomainEvent](DomainEvent.md)
- [UIEvent](UIEvent.md)
- [AppEvent](AppEvent.md)
- [category](category.md)
- [serialize](serialize.md)
<!-- OMEN:SEE_ALSO:END -->
