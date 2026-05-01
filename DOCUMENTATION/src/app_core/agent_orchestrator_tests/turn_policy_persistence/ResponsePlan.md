## ResponsePlan

**Syntax:**
`ResponsePlan::{VariantName}`

**Description:**
Defines possible actions or plans for how an agent should proceed after generating a response. This enum dictates whether tool calls are required or if processing should terminate.

**Parameters:**
N/A

**Returns:**
N/A

**Example:**
```rs
let plan = ResponsePlan::ToolCallsReadFile;
if let ResponsePlan::Stop = current_plan {
    // Handle stopping the agent flow
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CallSnapshot](CallSnapshot.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
