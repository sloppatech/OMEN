## CallSnapshot

**Syntax:**
```rs
struct CallSnapshot {
    tool_names: Vec<String>,
    has_router_prompt: bool,
}
```

**Description:**
A snapshot structure used to capture the relevant context of a call, including which tools were involved and if a router prompt was presented.

**Parameters:**
(N/A - Structure)

**Returns:**
(N/A)

**Example:**
```rs
let snapshot = CallSnapshot { 
    tool_names: vec!["ToolA".to_string(), "ToolB".to_string()], 
    has_router_prompt: true 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ResponsePlan](ResponsePlan.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
