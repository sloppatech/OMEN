## ToolLogEntry

**Syntax:**
```rs
pub struct ToolLogEntry {
    pub name: String,
    pub elapsed: Option<Duration>,
    pub done: bool,
}
```

**Description:**
Represents a single entry in the tool log, containing identification and status information.

**Parameters:**
- `name` — The identifier or name of the logged tool operation.
- `elapsed` — Optional duration indicating time elapsed since start.
- `done` — Boolean flag indicating whether the operation is complete.

**Example:**
```rs
let entry = ToolLogEntry {
    name: String::from("Compile"),
    elapsed: Some(Duration::new(10, 0)),
    done: true,
};
```
