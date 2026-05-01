## hash_args

**Syntax:**
```rs
fn hash_args(tool_name: &str, args: &serde_json::Value) -> u64
```

**Description:**
Computes a 64-bit hash value for a tool execution by combining the tool's name and its arguments. It serializes the JSON argument value to a canonical string representation before hashing.

**Parameters:**
- `tool_name` — The name of the tool being executed, used as part of the hash input.
- `args` — The arguments passed to the tool in `serde_json::Value` format; serialized if not already a simple type.

**Returns:**
A unique `u64` integer representing the combined state of the tool name and its arguments. If serialization fails, an empty string is used for the arguments portion.

**Example:**
```rs
let args = serde_json::json!({"key": "value", "count": 5});
let hash = hash_args("ls_tool", &args);
// Returns a deterministic u64 based on "ls_tool" and the serialized JSON string.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [Session](Session.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
<!-- OMEN:SEE_ALSO:END -->
