## ToolCallQualityCase

**Syntax:**
```rs
struct ToolCallQualityCase {
    name: &'static str,
    calls: Vec<(String, serde_json::Value)>,
    preferred: Vec<&'static str>,
    forbidden: Vec<&'static str>,
    max_completed_tools: usize,
}
```

**Description:**
Defines a single test case for evaluating the correctness and constraints of tool call executions.

**Parameters:**
- `name` — A static string identifier for the specific test case.
- `calls` — A vector of tuples containing the tool name and its associated JSON arguments.
- `preferred` — A list of tool names that are expected to be utilized in a successful execution.
- `forbidden` — A list of tool names that must not be invoked during the evaluation.
- `max_completed_tools` — The maximum threshold of successfully completed tools permitted for the case to remain valid.

**Example:**
```rs
let case = ToolCallQualityCase {
    name: "weather_lookup_success",
    calls: vec![("get_weather".to_string(), json!({"location": "London"}))],
    preferred: vec!["get_weather"],
    forbidden: vec!["delete_user"],
    max_completed_tools: 1,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_101_tool_call_quality](compute_eval_101_tool_call_quality.md)
<!-- OMEN:SEE_ALSO:END -->
