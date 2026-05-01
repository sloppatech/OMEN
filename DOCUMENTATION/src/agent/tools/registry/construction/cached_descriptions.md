[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## cached_descriptions

**Syntax:**
```rs
pub fn cached_descriptions(tools: &[Box<dyn Tool>]) -> String;
```

**Description:**
Generates a formatted string containing the human-readable descriptions and JSON schemas of all provided tools. This function is typically used to construct system prompts or documentation for tool registries.

**Parameters:**
- `tools` — A slice of boxed trait objects implementing the `Tool` interface. Each tool contributes its name, description, and schema parameters to the output.

**Returns:**
A single string where each tool's information is separated by a newline character (`\n`). The format for each line is: `- Name: Description (params: JSON_SCHEMA)`.

**Example:**
```rs
// Given two tools, the function returns:
// "- search_web: Searches the internet (params: {\"query\": \"string\"})\n- get_weather: Fetches current weather (params: {\"location\": \"string\"})"
let description_text = cached_descriptions(&my_tool_list);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_tools](build_tools.md)
<!-- OMEN:SEE_ALSO:END -->
