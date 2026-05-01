<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0001: Toward a Sovereign “Archon” Core (Events/Commands/State)

- Status: Implemented (2026.04.07)
- Owners: repo maintainers

## Context

Omen is a single-process Rust/Tokio TUI app that integrates:

- UI rendering/input (`ratatui`/`crossterm`, `src/app.rs`, `src/ui/*`)
- LLM streaming + tool-calling (`src/agent/session.rs`, `src/llm/openai_compat.rs`)
- storage (`src/storage/*`)
- indexing (`src/indexer/*`)
- tools: built-ins + YAML plugins + MCP tools (`src/agent/tools.rs`, `src/mcp/*`)
- optional vector DB / Qdrant (`src/vectordb/mod.rs`)

The repo already contains the main pieces of an event-driven “sovereign core”:

- Typed events `AppEvent::{UI,Domain,System}` (`src/app_core/events.rs`)
- A broadcast `EventBus` (`src/app_core/bus.rs`)
- A reducer-backed state store (`src/app_core/state/*`) applied by `ArchonManager` (`src/app_core/archon.rs`)
- A centralized command executor with injected capabilities (`CommandBus`, `src/app_core/bus_commands.rs`)
- An audit log that records events (`src/app_core/audit.rs`)

However, the current system appears mid-migration and has multiple overlapping pathways:

- Chat streaming initiation and control is split across `Session` and `CommandBus`:
  - `CommandBus::execute(StartChat)` triggers `Session::start_chat_streaming`, which calls back into `CommandBus` via `CompleteChat`.
- UI updates can occur via:
  - `ArchonState` changes + `SystemEvent::StateSynced`
  - and a separate `AgentEvent` mpsc channel used by the TUI loop (`src/main.rs`).
- `ArchonManager` publishes `StateSynced` after handling most events, which can increase bus chatter and makes feedback loops easier to create if any subscriber publishes in reaction.

We want the architecture to be:

- easier to reason about under concurrency and streaming
- auditable and debuggable
- extensible (plugins/MCP/tools)
- safe (tool execution policy)

## Decision

Adopt (and complete) a “sovereign core” pattern:

1. **Single source of truth**: UI reads *only* from `ArchonState` (or a derived projection). All other UI-side mutable mirrors are transitional and should be removed.
2. **Single owner of side effects**: all side effects (LLM calls, tool execution, storage writes, MCP I/O, indexing) are invoked through `CommandBus` command handlers.
3. **Pure reducers**: `ArchonState::apply(event)` remains pure; it must not perform I/O.
4. **Explicit flow**:
   - UI produces `UIEvent` facts.
   - `CommandBus` executes `AgentCommand`s and publishes `SystemEvent`/`DomainEvent` results.
   - `ArchonManager` applies all events to state and audits them.
5. **One chat/tool loop owner**: move the orchestration loop (streaming + tool-call/resume) into one place:
   - Preferred: `CommandBus` owns orchestration; `Session` becomes a state container + helpers (history, summarization, loop-mitigation), not an executor that calls back into the bus.

## Options considered

### Option A (recommended): `CommandBus` owns orchestration

- `CommandBus` implements “agent run” commands such as:
  - `StartChat(input)` → emits streaming events
  - `ExecuteTool(tool_call)` → emits tool start/completed/failed events
  - `ResumeWithToolResult(...)`
- `Session` holds history, tokens, summary, loop-guards; it is mutated via commands and its deltas are reflected into events/state.

Pros:
- One place to reason about side effects and ordering.
- `Archon` can enforce invariants and audit everything.
- UI becomes simpler: subscribe to events/state only.

Cons:
- Larger `CommandBus` responsibilities unless split into sub-handlers/modules.

### Option B: `Session` owns orchestration

- `Session` owns streaming + tools end-to-end and publishes events directly.
- `CommandBus` becomes a narrow “capabilities façade” called by `Session`.

Pros:
- Keeps agent logic localized.

Cons:
- Harder to enforce a single side-effect gateway and auditing discipline.
- More tempting to bypass command semantics and mutate state in multiple places.

### Option C: Keep the current hybrid

Pros:
- Minimal short-term refactor.

Cons:
- Continues split responsibilities, duplicated channels, and ambiguous authority.

## Consequences

### Positive

- A clearer mental model:
  - events describe what happened
  - commands describe what to do
  - state is derived deterministically from events
- Better observability:
  - audit log becomes a replay/debug tool
  - fewer “hidden” state mutations outside the core
- More robust concurrency:
  - explicit control over streaming/task lifetimes and cancellation
- Easier to evolve tool integrations (plugins/MCP) behind a stable gateway.

### Negative / risks

- Requires careful migration to avoid breaking user-visible behavior.
- May temporarily increase code until legacy pathways are removed.
- If `CommandBus` grows unchecked, it becomes a monolith; we must modularize handlers.

## Migration plan (incremental)

1. **Define authority**:
   - Declare `ArchonState` as UI-authoritative; document which UI fields are derived vs local-only.
2. **Unify streaming ownership**:
   - Deprecate the `StartChat` → `Session::start_chat_streaming` callback path.
   - Implement a single command that owns the streaming task lifecycle and cancellation.
3. **Retire the parallel `AgentEvent` channel**:
   - Replace `AgentEvent`-driven UI updates with `DomainEvent`/`SystemEvent` + state projection.
4. **Reduce bus chatter**:
   - Replace unconditional `StateSynced` publishes with:
     - (a) state-changed only, and/or
     - (b) coalesced redraw requests.
5. **Split “god modules”**:
   - Factor `ToolRegistry` into: policy, discovery/loading, execution harness, MCP wrapper.
6. **Add invariants and tests**:
   - Unit tests for reducer purity and for “no side effects outside command handlers”.

## Notes / critique of the current architecture (why this ADR exists)

What’s already strong:

- capability injection via traits (`LlmProvider`, `StorageRepo`, `Indexer`)
- event-driven design fits TUI + streaming well
- tool extensibility (plugins + MCP) with security gating
- audit logging as a foundation for reproducibility

What’s currently costly:

- split chat orchestration across `Session` and `CommandBus`
- multiple UI update channels (events/state + mpsc `AgentEvent`)
- `StateSynced` for every event increases coupling and feedback-loop risk
- `ToolRegistry` has too many responsibilities in one module

## Implementation notes (rolling)

### 2026.04.07 — Chat/tool orchestration loop (incremental)

Completed:

- Tool-call proposals are emitted as a typed domain event with a `session_id`:
  - `DomainEvent::ToolCallsProposed { session_id, calls }`
- Tool confirmation policy moved out of `App` and into the sovereign core:
  - `CommandBus` uses `app_core::tool_policy::ToolPolicy` to decide auto-exec vs prompt.
  - Tool prompts are replayable domain facts:
    - `DomainEvent::ToolPromptPresented { session_id, call }`
    - `DomainEvent::ToolPromptCleared { session_id }`
  - Tool decisions are replayable domain facts (UI-originating, domain-categorized input):
    - `DomainEvent::ToolDecisionConfirmed { session_id, call, allow_session }`
    - `DomainEvent::ToolDecisionDenied { session_id, call }`
- Tool execution + resume is now a first-class command path (side effects stay in `CommandBus`):
  - `AgentCommand::BeginToolBatch { session_id, calls }` starts a deterministic batch.
  - `AgentCommand::ToolBatchConfirm { .. }` executes the tool and resumes streaming when the batch completes.
  - `AgentCommand::ToolBatchDeny { .. }` records a cancellation result and resumes streaming when the batch completes.
- Removed unused hybrid commands (`ContinueChat`, `ResumeWithTool`) now that the tool loop is centralized.
- “Allow session” is now core-owned runtime policy (not a UI-only config mutation):
  - `DomainEvent::ToolDecisionConfirmed { .., allow_session }` carries the allowlist intent.
  - `CommandBus` maintains session allowlists in its `SecurityConfig` and exposes small mutators.
- Config changes now propagate into core tool execution:
  - `SystemEvent::ConfigChanged` updates `CommandBus` config/security snapshots
- Retired the parallel `AgentEvent` UI-update channel entirely:
  - Orchestrator publishes only `AppEvent::{Domain,System}` updates
  - CommandBus no longer accepts/forwards `mpsc::Sender<AgentEvent>`
- Began splitting the `ToolRegistry` “god module”:
  - `ToolRegistry` extracted to `src/agent/tools/registry.rs` (while keeping tool implementations in `src/agent/tools.rs`)
  - Tool implementations moved to per-tool files under `src/agent/tools/**` and included from `src/agent/tools.rs` for surgical, low-churn self-modification (one tool per file).
  - Unit tests follow the same “surgical file” approach:
    - Production modules include `#[cfg(test)] #[path = \"*_tests/mod.rs\"] mod tests;`
    - Each test lives in its own file under `*_tests/` (grouped by concern), keeping diffs small and localized.
  - Added unit tests locking in tool-loop invariants (prompt/decision as domain facts) and tool-call parsing.

Known limitations (explicitly accepted for this migration slice):

- Multi-tool-call batches are supported:
  - Tool calls are executed/prompted in deterministic order.
  - The LLM is resumed once per batch with a single assistant tool-call message containing *all* tool calls,
    followed by one tool output message per call.

Follow-on ADRs:

- ADR 0002: Guardrails + `ToolRegistry` decomposition (reducer purity tests, side-effect gateway invariants, and further modularization without re-monolithizing).

Progress:

- Added unit tests that lock in tool-batch ordering, allow-session auto-exec semantics, and `execute_command` “allow once” ephemerality.
- Extended the unit-test suite to cover:
  - Tool-batch finalization cleanup (batch removed after resume) and resume/cancellation persistence behavior.
  - `execute_command` allow-session persistence (command base stays in session allowlist).
  - Core “safety + extensibility” primitives: prompt-injection scanning, MCP tool catalog versioning/snapshots, ToolRegistry plugin YAML loading/schema defaults, and MCP tool callability.
