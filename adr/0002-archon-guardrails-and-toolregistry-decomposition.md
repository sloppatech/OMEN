<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0002: Guardrails + `ToolRegistry` Decomposition (Invariants/Tests/Modules)

- Status: Implemented (2026.04.07)
- Owners: repo maintainers

## Context

ADR 0001 establishes a sovereign core pattern where:

- UI is a projection of `ArchonState` (reducers remain pure).
- Side effects (LLM, tools, storage, MCP) are executed through `CommandBus`.
- Tool prompting/decisions are replayable domain facts.

After the migration slice, the architecture is improved but still needs guardrails to prevent regressions and continued modularization to avoid new “god modules”.

## Decision

1. **Add explicit invariants + tests** that enforce:
   - reducer purity (“no I/O in reducers” by construction and by convention)
   - “single side-effect gateway” (tool execution, storage writes, and LLM calls occur only inside `CommandBus` / orchestrator command handlers)
   - deterministic ordering + replayability of tool prompt/decision events
2. **Further decompose `ToolRegistry` responsibilities** into narrow submodules without changing external behavior:
   - policy (prompt vs auto-exec) remains isolated (`app_core::tool_policy`)
   - discovery/loading (built-ins, YAML script tools, MCP) separated from execution harness
   - MCP wrapper kept isolated behind stable `ToolRegistry` APIs

## Implementation plan (incremental)

- **Invariants/tests**
  - Add unit tests around the command/event loop asserting:
    - tool prompts/decisions are persisted as `DomainEvent`s and are sufficient to reconstruct prompt state
    - tool execution events bracket execution (`ToolCallStarted` → `ToolCallCompleted/Failed`) and are emitted exactly once per call
    - storage persistence happens for tool outputs on both success and deny paths
  - Add reducer-level tests for:
    - prompt state derivation from domain events
    - “StateSynced” coalescing does not mutate domain state
- **Modularization**
  - Split `ToolRegistry` into internal submodules (no public API changes):
    - `registry::{construction, discovery, execution, mcp}` (names tbd)
  - Keep “one tool per file” convention for built-ins (already done in ADR 0001).

## Consequences

- Reduced regression risk: invariants become executable and enforceable.
- Enables surgical self-modification and safer refactors by keeping responsibilities small and tested.
- Slight increase in module/file count, offset by improved locality and maintainability.

## Implemented (2026.04.07)

- `ToolRegistry` decomposed into a directory module: `src/agent/tools/registry/{mod,construction,dispatch,schemas,mcp}.rs`.
- Guardrail tests added for:
  - tool failure bracketing (`ToolCallStarted` → `ToolCallFailed` only)
  - tool-batch failure persistence + resume (`ToolResumed` + persisted tool output)
  - reducer no-op guarantee for `SystemEvent::StateSynced`
