> **This is highly experimental software.**
> If you are not into studying how AI agents fail, improve, and occasionally succeed
> at rewriting their own source code — this is not for you.
> If you want a coding agent that "just works", look elsewhere.
>
> **OMEN is for you if:**
> - You want to watch a local LLM attempt to modify a live Rust codebase and study
>   what breaks and why.
> - You are interested in self-modification loop (SML) research: diff-generation
>   failure modes, validation harnesses, and what it actually takes for a model to
>   apply a surgical code change.
> - You want a platform for running your own SML benchmarks with your own models,
>   tasks, and infrastructure.
> - You are comfortable reading experiment logs, ADRs, and failure taxonomies as
>   primary documentation.
> - You think the gap between "model understands the task" and "model produces a
>   correct unified diff" is an interesting research problem.
>
> The benchmark task that motivated much of this infrastructure — making two menu
> toggle items display a dynamic `[X]`/`[ ]` state, a change that requires ~4 lines
> of Rust — has not been autonomously completed after ~8 sessions and ~35+
> selfmod attempts across multiple models. That is the point.

---

# ARCHON Architecture (OMEN)

This repository contains the **OMEN** terminal agent and its governing architecture: **ARCHON**.

ARCHON is a pragmatic synthesis of:
- **Hexagonal / Ports & Adapters** (capability traits; pluggable providers)
- **CQRS** (commands express intent; events represent facts)
- **Event-sourced style state reduction** (state is derived from an event stream)
- **Audit-first operation** (every event/command is logged)

The goal is simple: **make state sovereign, effects explicit, and the UI reactive**.

> Implementation lives in this repository root (Rust crate). Architecture decisions are recorded in `adr/`.
> For installation, configuration, and keyboard controls see [`Markdown_Files/USER_GUIDE.md`](Markdown_Files/USER_GUIDE.md).

---

## The Core Loop

At runtime, the system forms a closed loop:

```
Keys/UI → App (UI shell)
      → EventBus (publish AppEvent)
      → ArchonManager (reduce into ArchonState; audit; react)
      → CommandBus (execute side effects behind traits)
      → EventBus (publish resulting events)
      → App syncs from ArchonState and renders
```

### Single Source of Truth

The sovereign runtime state is `ArchonState`:
- `src/app_core/state/archon.rs`

The UI does **not** own domain truth. It emits events/commands and renders snapshots.

---

## Key Concepts

### 1) Commands (intent)

Commands are explicit intentions that may cause side effects:
- `src/app_core/commands.rs` (`AgentCommand`)

They are executed by the `CommandBus`:
- `src/app_core/bus_commands.rs`

Examples:
- `AgentCommand::StartChat { .. }`
- `AgentCommand::LoadModel { .. }`
- `AgentCommand::RefreshModels`

### 2) Events (facts)

Events are broadcast facts about what happened:
- `src/app_core/events.rs`

They are published through the `EventBus`:
- `src/app_core/bus.rs`

Event categories:
- `SystemEvent` (connectivity, models, indexing, docs progress, etc.)
- `DomainEvent` (chat streaming, tool calls, errors, etc.)
- `UIEvent` (UI intent: focus/pane changes, input submitted, overlays, etc.)

### 3) State (reduction)

`ArchonState::apply(event)` is the reducer:
- `src/app_core/state/archon.rs`

The state can also “predict” deterministic diffs for some commands:
- `ArchonState::simulate(command)`

### 4) Sovereign UI chrome

UI chrome (focus + pane visibility) is also sovereign state:
- `src/app_core/state/ui_chrome.rs` (`UiChromeState`, `PaneId`)
- `src/app_core/state/focus.rs` (`Focus`)

The App emits UI events such as:
- `UIEvent::SetFocus(Focus)`
- `UIEvent::SetPaneVisible { pane, visible }`
- `UIEvent::TogglePane(PaneId)`

and then syncs from `ArchonState.ui` before rendering.

### 5) Capability purity (ports/adapters)

All I/O must cross a trait boundary:
- `src/app_core/interfaces.rs`

Key ports:
- `LlmProvider`
- `StorageRepo`
- `Indexer`

This prevents UI code from instantiating adapters directly and keeps effects testable.

Provider-agnostic model inventory is exposed as:
- `LlmProvider::list_model_inventory() -> Vec<LlmModelInfo>`

---

## Where the “Archon” Lives (File Map)

Core architecture:
- `src/app_core/archon.rs` — `ArchonManager` (event loop, audit, reactive dispatch)
- `src/app_core/state/archon.rs` — `ArchonState` (reducer + simulation)
- `src/app_core/bus.rs` — `EventBus`
- `src/app_core/bus_commands.rs` — `CommandBus` (single side-effect gateway)
- `src/app_core/registry.rs` — `CapabilityRegistry` (wiring of ports/adapters)
- `src/app_core/interfaces.rs` — port traits + `LlmModelInfo`
- `src/app_core/audit.rs` — audit JSONL logging
- `src/app_core/agent_orchestrator.rs` — agent turn lifecycle (kickoff → stream → tool-batch → resume)
- `src/app_core/context_pipeline.rs` — SCP-based structured context injection (Phase 4)
- `src/app_core/scp_inventory.rs` — DB-backed SCP inventory + session “last SCP” pointer
- `src/app_core/tool_router.rs` — deterministic tool allowlisting (heuristic router)
- `src/app_core/tool_arg_emitter.rs` — schema-based tool-argument repair pass
- `src/app_core/tool_policy.rs` — tool confirmation policy decisions (`AutoExecute` / `PromptUser`)
- `src/app_core/health_logs.rs` — health overlay data structures + audit tail
- `src/app_core/input.rs` — input edit operations (`InputEditOp`)
- `src/app_core/model_ids.rs` — model ID helpers

UI shell (intentionally “dumb” over time):
- `src/app.rs` — renderer + local caches + event emission (Phase 5 refactor target)
- `src/app_core/render.rs` — TUI rendering logic
- `src/app/key_router.rs` — key routing (emits UI events / commands)

---

## How to Extend ARCHON

### Add a new capability (port)

1. Add a trait method (or new trait) in `src/app_core/interfaces.rs`.
2. Implement it in an adapter (e.g. `src/llm/*`, `src/storage/*`).
3. Register it via `CapabilityRegistry::builder(...)` in `src/main.rs`.

### Add a new command

1. Add an `AgentCommand` variant in `src/app_core/commands.rs`.
2. Implement it in `CommandBus::execute()` (`src/app_core/bus_commands.rs`).
3. Publish resulting `AppEvent`s (System/Domain/UI) via `event_bus.publish(...)`.
4. Teach `ArchonState::apply()` how to reduce the new events.

### Add a new UI intent

1. Add a `UIEvent` variant in `src/app_core/events.rs`.
2. Reduce it into sovereign UI state in `ArchonState::apply()`.
3. Emit it from the UI routers (`src/app/key_router.rs` or similar).

---

## Auditing & Observability

ARCHON assumes that if it’s not auditable, it’s not real.

- `ArchonManager` writes audit logs (JSONL) via `AuditLogger`.
- Commands are logged before execution; events are logged as they arrive.
- “State synced” notifications (`SystemEvent::StateSynced`) allow the UI to repaint reactively.

---

## Architecture Status

ARCHON is operational and sovereignty wiring is in place:
- Session ownership is in `CommandBus` (App does not own `Session`).
- UI chrome ownership is in `ArchonState.ui` (App emits UI events).
- Model inventory refresh is command-driven (`RefreshModels`).

Next work typically focuses on shrinking remaining App-held state into ArchonState without breaking the TUI.

---

## Sources, Repositories, and Research

This repo intentionally keeps **crate dependencies** in `Cargo.toml`/`Cargo.lock` and keeps **non-crate sources** (repos/papers/patterns) in dedicated docs:

- `CODE_SOURCES.md` — repositories used (and why), code ports/adaptations, “raided” pattern attributions, and papers/docs considered or implemented.
- `PAPERS_USED_AND_CONSIDERED.md` — a single index of all paper/article/doc links under `research/`, with status (implemented/considered) and rationale.
- `research/` — saved papers/notes that informed design decisions (including “considered but not implemented yet” items).
- `used_repos/` and `raided_repos/` — local study copies of upstream projects used for reference while building OMEN (no guarantee of being up-to-date).

If you’re looking for “why does OMEN do X this way?”, start with `CODE_SOURCES.md` and the ADRs in `adr/`.
