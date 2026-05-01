## ToolBatch

**Syntax:**
```rs
pub struct ToolBatch {
    pub current: Option<ToolCall>,
    pub queue: VecDeque<ToolCall>,
    pub exchanges: Vec<(ToolCall, String)>,
}
```

**Description:**
Represents a batch of tool calls currently being processed by the command bus. It tracks the active call, pending items in the queue, and historical exchanges between calls and responses.

**Parameters:**
- `current` — The single `ToolCall` currently executing, or `None` if idle.
- `queue` — A deque holding `ToolCall` instances awaiting execution.
- `exchanges` — A vector recording pairs of executed `ToolCall`s and their corresponding response strings.

**Example:**
```rs
let mut batch = ToolBatch {
    current: None,
    queue: VecDeque::new(),
    exchanges: Vec::new(),
};
batch.current = Some(current_call);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [progress_tool_batch](progress_tool_batch.md)
- [session_resume_with_tool_batch_results](session_resume_with_tool_batch_results.md)
<!-- OMEN:SEE_ALSO:END -->
