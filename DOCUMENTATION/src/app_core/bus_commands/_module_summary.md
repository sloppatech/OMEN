# Module: `src/app_core/bus_commands`

## Purpose
Manages asynchronous execution of tool call batches within the command bus architecture, handling safe auto-execution, user interaction for restricted actions, and background session resumption without propagating orchestration errors to callers.

## Architecture
The module centers on the `ToolBatch` struct, which tracks the active tool call, a queue of pending items, and historical exchanges. The flow relies on `progress_tool_batch` to iterate through calls in an async loop, while `session_resume_with_tool_batch_results` delegates heavy orchestration logic (`agent_orchestrator::run`) to background tasks, catching errors as domain events via the event bus.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`progress_tool_batch`](tool_batch/progress_tool_batch.md) | `fn` | Processes the next pending tool call for a specific session within an asynchronous loop. It handles auto-execution of safe tools, prompts the user for decisions on restricted actions, and resumes the session once all batched calls are finalized. |
| [`session_resume_with_tool_batch_results`](tool_batch/session_resume_with_tool_batch_results.md) | `fn` | Asynchronously resumes a specific agent session by processing a batch of tool call results. It spawns the heavy-lifting `agent_orchestrator::run` logic in a background task and returns immediately upon successful submission. Any errors occurring during orchestration are caught and published as domain events via the event bus, ensuring the function itself does not propagate failures to the caller. |
| [`ToolBatch`](tool_batch/ToolBatch.md) | `struct` | Represents a batch of tool calls currently being processed by the command bus. It tracks the active call, pending items in the queue, and historical exchanges between calls and responses. |

## Dependencies
- `crate::agent`
- `crate::app_core`
- `std::collections`
- `super`


## Entry Points
- `progress_tool_batch`: Processes the next pending tool call for a specific session within an asynchronous loop. - `session_resume_with_tool_batch_results`: Asynchronously resumes a specific agent session by processing a batch of tool call results.
