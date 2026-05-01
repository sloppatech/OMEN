## get_schemas

**Syntax:**
```rs
pub fn get_schemas(reg: &ToolRegistry) -> Vec<serde_json::Value>
```

**Description:**
Constructs and returns a vector of JSON objects representing the function schemas for all available tools, including both native registry tools and MCP (Model Context Protocol) snapshot tools. Each schema object follows the standard "type": "function" format with metadata on name, description, and parameters.

**Parameters:**
- `reg` — A reference to a `ToolRegistry` instance containing the collection of registered tools and MCP configurations.

**Returns:**
A vector (`Vec<serde_json::Value>`) where each element is a JSON object describing a tool's function schema (name, description, and parameters).

**Example:**
```rs
// Assuming 'reg' is a valid ToolRegistry instance:
let schemas = get_schemas(&reg);
println!("Total functions available: {}", schemas.len());
```
