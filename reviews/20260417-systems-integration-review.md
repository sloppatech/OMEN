# Systems Integration Review (2026-04-17)

Reviewed by: Codex  
Status: **Open**

---

## Summary

OMEN's core runtime wiring is materially good. The strongest seams are the context stack
(`agent_orchestrator` -> `Session` -> prompt assembly -> audit/tool visibility) and the selfmod
path (`tool_router` -> gating -> `selfmod_plan` / `selfmod_apply` -> inventory -> rollback).

The main weaknesses are not missing features so much as integration drop-offs between systems:

- tool-routing and selfmod gating do not persist across resumed tool turns
- eval/analyzer remains mostly operator-facing instead of closed-loop runtime-facing
- several implemented systems are still weakly surfaced through the router and ARCHON state

---

## Findings

### 1. High: tool routing and selfmod gating are lost after the first tool pause

The orchestrator applies the routed allowlist and router prompt on the initial user kickoff:

- `src/app_core/agent_orchestrator.rs:75`
- `src/app_core/agent_orchestrator.rs:78`

But on `Continue`, `ToolResult`, and `ToolBatchResults`, it clears both before resuming:

- `src/app_core/agent_orchestrator.rs:132`
- `src/app_core/agent_orchestrator.rs:151`
- `src/app_core/agent_orchestrator.rs:172`

Once cleared, `Session::tool_schemas_for_llm()` falls back to the full schema set:

- `src/agent/session.rs:564`

Impact:

- an edit turn can begin correctly constrained toward `selfmod_plan` / `selfmod_apply`
- after the first tool round-trip, the resumed generation can regain direct mutation tools
- the router becomes a first-hop hint instead of a turn-scoped control surface

Recommendation:

- persist router decision + post-gating allowlist for the full user turn
- only clear them when a new user turn begins, not after every tool resume

### 2. Medium: the eval/analyzer stack is implemented, but not wired into a real closed loop

The eval stack is real and usable:

- CLI entrypoints exist for `eval run`, `eval analyze`, and `eval search` in `src/cli.rs:166`
- Health overlay state is fed from `latest.json`, `result.json`, and `analysis.json` in
  `src/app/eval_status.rs:54`

What is missing is runtime integration back into the agent loop:

- no agent tool surface for eval execution or analyzer inspection was found
- no orchestrator path feeds eval/analyzer outcomes back into planning or repair
- the system is operator-driven rather than autonomous in this area

Impact:

- ADR 0012 is materially landed
- ADR 0006 remains only partially wired in practice

Recommendation:

- add an agent-facing eval tool or command bridge
- make analyzer output consumable by the planning/selfmod loop
- emit eval result summaries as first-class runtime signals, not just CLI artifacts

### 3. Medium: the router only gives first-class treatment to a narrow subset of implemented systems

The heuristic router currently supports only three intents:

- `Docs`
- `Indexing`
- `EditPatch`

See:

- `src/app_core/tool_router.rs:3`
- `src/app_core/tool_router.rs:28`

This means several implemented systems are available but not first-class in routing:

- eval/analyzer
- model/provider operations
- multi-agent workflows beyond the hardcoded selfmod branch
- operator-observability tasks as a category

Impact:

- many shipped capabilities rely on the model discovering them from the general tool list
- routing quality will degrade as the tool surface grows

Recommendation:

- extend the router from a 3-intent keyword classifier into a broader capability router
- add explicit categories for eval, observability, model/runtime ops, and multi-agent flows

### 4. Low: prompt-assembly observability is not fully promoted into ARCHON state

`PromptAssemblyCompleted` exists and is audit-logged:

- `src/app_core/archon.rs:158`

But the ARCHON reducer currently ignores it:

- `src/app_core/state/archon.rs:152`

Tool-level visibility is good:

- `context_status`
- `context_explain`

But sovereign state visibility is weaker than it should be for a cross-cutting runtime system.

Impact:

- prompt assembly is inspectable through tools and audit
- it is not yet first-class in the main UI state model

Recommendation:

- persist a compact assembly summary in ARCHON state
- expose profile / included / dropped / token totals in the core UI surfaces

### 5. Low: tool-router telemetry reports the wrong tool count under selfmod gating

The allowlist is mutated before being applied to the session:

- `src/app_core/agent_orchestrator.rs:76`

But the emitted `ToolRouterActivated.tool_count` still uses the original decision count:

- `src/app_core/agent_orchestrator.rs:98`

Impact:

- operator telemetry can disagree with the actual allowlist shown to the model
- this is especially undesirable on edit/selfmod turns where safety context matters

Recommendation:

- emit the post-gating allowlist count, not the pre-gating count

---

## What Is Solid

### Context stack

This is currently the best-wired subsystem family in the repo:

- `agent_orchestrator` injects structured context before LLM turns
- `Session` assembles artifact-backed hidden context
- prompt assembly emits audit-visible summaries
- `context_status` and `context_explain` provide direct inspection paths

This is a real system, not a bundle of isolated features.

### Selfmod path

The selfmod path has strong architectural coherence:

- router steering into edit flows
- gating toward `selfmod_plan` / `selfmod_apply`
- MoA candidate selection for `selfmod_plan`
- tool-argument repair
- persisted selfmod inventory
- validation and rollback behavior

This is one of the clearest examples in the repo of an ADR becoming a real end-to-end runtime path.

### Eval operator surface

The eval stack is well wired for operator use:

- CLI run/analyze/search entrypoints
- durable result artifacts
- `latest.json` indirection
- Health overlay loading of latest result and analysis

The gap here is not implementation quality, but runtime-loop integration.

---

## Main Improvement Areas

### 1. Preserve turn policy across tool resumes

This is the highest-value fix. Router prompts and tool allowlists should survive until the turn is
actually over.

### 2. Close the eval/analyzer loop

Turn evals from a good operator subsystem into a runtime-native subsystem the agent can use
directly.

### 3. Promote prompt assembly into sovereign UI state

Prompt assembly is now important enough to deserve first-class state and UI treatment, not just
audit log lines and ad hoc tools.

### 4. Broaden the router

As the tool surface grows, the current keyword classifier will become the limiting factor for
discoverability and disciplined tool use.

### 5. Continue extracting oversized integration files

Several central integration files remain oversized:

- `src/app_core/agent_orchestrator.rs`
- `src/app_core/bus_commands.rs`
- `src/app_core/state/archon.rs`

This does not mean they are badly designed, but it does raise the risk that future wiring changes
will regress each other.

---

## Overall Assessment

The repo is not suffering from "lots of ADRs, little integration." The opposite is mostly true:
the important systems are real and load-bearing.

The quality bar now shifts from feature landing to seam hardening:

- keep turn-scoped policy truly turn-scoped
- make eval/analyzer part of the runtime loop
- upgrade observability systems from audit-only to state-visible
- keep extracting the central integration files before new cross-system work accumulates there
