## serialize

**Syntax:**
```rs
fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>
```

**Description:**
Implements serialization for `AppEvent`, encoding the event category and the specific variant data into a map format using Serde.

**Parameters:**
- `serializer` — The Serde serializer instance used to write the output data.

**Returns:**
A `Result` containing either the serialized success value (`S::Ok`) or a serialization error (`S::Error`).

**Example:**
```rs
// Usage within a generic serialization context, e.g., serde_json:
let json = serde_json::to_string(&event)?; 
// Output example: {"category":"System","event":"SomeEvent"}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AppEvent](AppEvent.md)
- [category](category.md)
- [SystemEvent](SystemEvent.md)
- [DomainEvent](DomainEvent.md)
- [UIEvent](UIEvent.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
