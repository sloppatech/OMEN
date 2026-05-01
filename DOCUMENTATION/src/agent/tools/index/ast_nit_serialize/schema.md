## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object that defines valid parameters for AST serialization operations on Rust source files.

**Parameters:**
- `path` — Required path to a Rust source file (string).
- `symbol` — Optional symbol name (fn/struct/enum/trait) to serialize only that symbol's snippet (string).
- `start_line` — Optional 1-based start line for serializing a line range snippet (integer).
- `end_line` — Optional 1-based end line, inclusive, for line range snippets (integer).
- `include_unnamed` — Include unnamed punctuation nodes; defaults to false (boolean).
- `max_nodes` — Maximum AST nodes before truncation; defaults to 50000 (integer).
- `max_output_chars` — Maximum output characters before truncation; defaults to 200000 (integer).
- `max_leaf_text_len` — Maximum captured identifier/literal length; defaults to 80 (integer).

**Returns:**
A `serde_json::Value` containing the JSON Schema object with type "object", properties definition, and required field list.

**Example:**
```rs
let schema = my_tool.schema();
println!("{}", serde_json::to_string_pretty(&schema)?);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AstNitSerializeTool](AstNitSerializeTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [extract_line_range](extract_line_range.md)
<!-- OMEN:SEE_ALSO:END -->
