<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0013: Multi-Agent Workflows (Local 1–2 GPU Baseline; Optional Scale-Out)

- Status: Accepted (2026.04.12)
- Owners: repo maintainers
- Related:
  - ADR 0001 (Sovereign core / audit-first)
  - ADR 0004 (Graph memory + deterministic planning surfaces)
  - ADR 0005 (Self-modification guardrails)
  - ADR 0012 (Eval harness + analyzer + variant search)

## Context

OMEN must remain first-class on **1–2 GPUs** (and often a single machine), but many users will
run OMEN with more compute (extra machines on a LAN, or cloud workers). Multi-agent workflows
are a practical way to improve reliability and throughput by:

- role specialization (planner/coder/reviewer/tester)
- cross-checking / independent proposals
- bounded ensembling (multiple candidates, pick best by deterministic checks)
- explicit evaluation + analysis loops (ADR 0012)

## Decision

Adopt a staged “multi-agent” workflow design where **multi-agent is primarily an orchestration
pattern**, not necessarily parallel inference. The default implementation remains compatible
with 1 GPU, while enabling optional scale-out.

### Stage 0 — Single-model, multi-role (sequential; default)

Implement multi-agent as **multiple roles executed serially** (often by the same local model):

- Supervisor: scopes task, chooses checks/evals, selects tools
- Specialist(s): propose candidate patches/designs
- Verifier: reviews diffs against constraints, runs targeted validations, rejects unsafe plans

This yields “multi-agent benefits” without requiring parallel inference capacity.

### Stage 1 — Cheap parallelism via deterministic tools (still 1 GPU)

Parallelize what is cheap and reliable:

- repo search, graph queries, impact analysis
- formatting / static checks (where configured)
- test selection heuristics

Keep LLM calls serialized; use the Event/Audit substrate to preserve debuggability.

### Stage 2 — Optional scale-out workers (LAN/cloud; non-required)

Add optional “worker runs” (local second box or cloud):

- run N candidate patch attempts (bounded)
- run multiple independent reviewers/critics
- run variant trials tied to ADR 0012 evals

All worker results must return as **artifacts** (eval results, diffs, diagnostics) so that the
main OMEN instance remains reproducible and audit-friendly.

## Interfaces (v1 expectation)

- Every “agent role” execution must emit:
  - role name
  - inputs (SCP hash, plan id, tool calls)
  - outputs (patch candidates / decisions)
  - validations performed
- Selection must be explainable:
  - why candidate X was chosen over Y (scored by evals/checks, not vibes)
- Strict bounds:
  - max candidates, max retries, max tokens per role, max wall-clock per run

ADR 0012 is the canonical home for the eval/analyzer artifacts used by these workflows.

## Success criteria

- On a single GPU, OMEN can run “Supervisor → Coder → Reviewer → Tester” loops without needing
  additional infrastructure.
- With optional workers configured, OMEN can fan out bounded trials and converge to a selected
  winner with traceable artifacts and justification.

---

## Implementation Notes (rolling)

### Phase ordering

Three concrete implementations are planned, drawn from the validated source survey:

1. **Mixture-of-Agents (MoA) candidate selection** — Stage 1; no new infrastructure
2. **Graph of Thoughts (GoT) planning** — Stage 1; builds on existing graph store
3. **ChatEval-style Verifier role** — Stage 0; **deferred** pending hardware storage upgrade
   and ADR 0012 eval harness (Verifier scoring requires artifact-based evaluation)

**Shipped status (2026-04-13):** Implementation 1 is live in the current codebase.
Implementations 2 and 3 remain planned / deferred.

---

### Implementation 1 — MoA Candidate Selection

**Source:** `arxiv.org/abs/2406.04692`, `github.com/togethercomputer/moa`

**What it is:** Run `selfmod_plan` N times (sequentially on 1 GPU) at varied temperature
settings, but only against the `selfmod_plan` tool schema. Each response must emit exactly
one `selfmod_plan` tool call; invalid responses are discarded. A bounded selector then picks
one candidate before proceeding to `selfmod_apply`.

**Design:**

New config key under `selfmod`:
```yaml
selfmod:
  candidate_count: 2          # default 1 (current behaviour); max practical on 1 GPU: 3
  candidate_temperature_step: 0.15  # each run increments temperature by this amount
  candidate_selection: "first_passing"  # scoring strategy (see below)
```

Scoring strategies for `candidate_selection`:
- `first_passing` — first schema-valid candidate in the sampled batch; if none are
  schema-valid, fall back to the first candidate (default)
- `min_diff_passing` — smallest estimated line-count change among schema-valid candidates;
  if none are schema-valid, fall back to the smallest estimate overall
- `min_diff` — smallest estimated line-count change regardless of schema validity
  (debugging only)

**Integration point:** `selfmod_plan` already returns a structured plan. The candidate loop
wraps the existing call: generate N bounded completions with per-request sampling overrides,
expose only the `selfmod_plan` schema, reject responses that do not emit exactly one
`selfmod_plan` tool call, then select one candidate. `selfmod_apply` is unchanged — it
receives one plan, as today.

**Audit trail:** Each MoA run emits one `SystemEvent::MoaSelectionCompleted { report }` event
and a structured `selfmod` audit record. The `MoaSelectionReport` retains the selected
index/temperature/size estimate plus per-candidate outcomes, including retained tool-call
payloads and discard reasons (`no_toolcall`, `invalid_tool_count`, `wrong_tool`,
`schema_invalid`). This is the current Stage 1 artifact model; per-candidate eval scoring is
deferred to later ADR 0012-driven work.

**Bounds:** `candidate_count` is capped at 5 in code regardless of config (prevents
runaway token spend on a single selfmod cycle). At `candidate_count: 1` behaviour is
identical to today.

---

### Implementation 2 — Graph of Thoughts (GoT) Planning

**Source:** `arxiv.org/abs/2308.09687`, `github.com/spcl/graph-of-thoughts`

**What it is:** Structure the planning process as a directed graph of reasoning steps rather
than a single linear plan. GoT defines four primitive operations:

| Operation | GoT name | selfmod mapping |
|-----------|----------|-----------------|
| Produce new thoughts | Generate | Generate candidate sub-plans for each affected module |
| Score thought quality | Score | Run plan validator + static checks; assign numeric score |
| Refine a thought | Transform | Apply a critique pass to a low-scoring sub-plan |
| Merge multiple thoughts | Aggregate | Combine sub-plans from different modules into a coherent patch |

**Why this fits OMEN:** OMEN's graph store (`graph_files`, `graph_symbols`, `graph_edges`)
already models the codebase as a graph. GoT planning operates on a *reasoning* graph that
references the codebase graph — they share the same storage substrate. A GoT planning session
produces a `planning_graph` table (or ephemeral in-memory structure) of thought nodes and
scored edges.

**Design — planning graph schema (ephemeral per selfmod run):**
```
thought_node:
  id: uuid
  content: <plan fragment or reasoning step>
  score: f32          # 0.0–1.0; assigned by plan validator
  depth: usize        # 0 = root (original task description)
  operation: Generate | Score | Transform | Aggregate
  parent_ids: [uuid]  # for Aggregate nodes: multiple parents

thought_edge:
  from_id: uuid
  to_id: uuid
  relation: refines | aggregates | rejects
```

**Integration point:** Adds an optional `planning_mode: got` flag to `selfmod_plan`. When
set, the planner decomposes the task into sub-goals (one per affected module/symbol), scores
each independently, runs Transform on low-scoring nodes (up to `got.max_transform_depth`,
default 2), then Aggregates into the final patch. When `planning_mode: linear` (default),
existing behaviour is unchanged.

**Bounds:** `got.max_nodes` (default 12), `got.max_depth` (default 3), `got.max_wall_seconds`
(default 90). If bounds are hit, the highest-scoring complete path is used.

**Relationship to MoA:** GoT and MoA are orthogonal. GoT structures *how a single plan is
built*; MoA generates *multiple complete plans* and picks the best. They can be composed:
run GoT planning N times (MoA), pick the best resulting patch.

---

### Implementation 3 — ChatEval Verifier Role (DEFERRED)

**Source:** `arxiv.org/abs/2308.07201`, `github.com/thunlp/ChatEval`

**Deferred because:**
- Verifier scoring requires structured eval artifacts to compare candidates — this is
  ADR 0012 territory (eval harness + analyzer). Building Verifier without the harness means
  scoring is ad-hoc and not replayable.
- Hardware storage upgrade pending; running additional LLM critic passes on the current
  setup adds memory pressure during selfmod cycles.

**When to revisit:** After ADR 0012 Phase 1 (headless eval harness artifacts) is implemented.
The Verifier role slots in as a consumer of eval artifacts: it reads the candidate's
`result.json`, compares against the expected profile, and emits a structured
`VerifierDecision` event.

---

### Stage 2 — Scale-Out Workers (not yet planned)

Stage 2 (optional LAN/cloud workers running bounded trials) is not planned until Stage 1
(MoA + GoT) is validated in production. The artifact return model (workers return eval
results, diffs, diagnostics) depends on ADR 0012's artifact schema being stable.

---

## Sources not yet validated by human

The following sources informed the workflow patterns above. They should be reviewed and
confirmed by a human before being treated as canonical references.

- SWE-agent (agent interface for SWE-bench-style tasks) superceded by https://github.com/SWE-agent/mini-swe-agent/
- AutoGen (multi-agent conversation programming framework) superceded by https://github.com/microsoft/agent-framework
- MetaGPT (SOP-style multi-agent software generation) https://github.com/FoundationAgents/MetaGPT
- ChatDev (communicative agents for software development) https://github.com/OpenBMB/ChatDev
- AgentVerse (multi-agent collaboration / emergent behaviors) https://github.com/OpenBMB/AgentVerse
- Mixture-of-Agents (ensembling / aggregation patterns) https://arxiv.org/abs/2406.04692, https://github.com/togethercomputer/moa
- ChatEval (multi-agent evaluation / debate-style judging) https://arxiv.org/abs/2308.07201 , https://github.com/thunlp/ChatEval
- Graph of Thoughts (graph-structured reasoning/planning) https://github.com/spcl/graph-of-thoughts , https://arxiv.org/abs/2308.09687
- OpenHands (agentic coding platform; local + scalable execution) , https://github.com/OpenHands/OpenHands
