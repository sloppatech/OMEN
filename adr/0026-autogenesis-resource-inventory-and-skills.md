# ADR 0026: AutoGenesis-Inspired Resource Inventory and Skill Layer

- Status: Proposed (2026-04-20)
- Owners: repo maintainers
- Related:
  - ADR 0001 (ARCHON sovereign core / audit-first runtime)
  - ADR 0005 (Phase 5 Self-Modification Surgicality)
  - ADR 0012 (Eval Harness + Analyzer + Variant Search)
  - ADR 0018 (Context IO Compression and Budgeted Context Assembly)
  - ADR 0019 (Sycophancy Guard and Epistemic Policy)
  - ADR 0024 (Selfmod Tool Workflow Guidance)
  - ADR 0025 (Selfmod Quality Control and Rich Validation)
  - `repos/AutoGenesis/`
  - `reviews/20260418-autogenesis-agp-vs-omen.md`
  - `reviews/20260418-autogenesis-vs-omen-source-review.md`

---

## Context

OMEN and AutoGenesis share the same high-level objective: an LLM agent should improve over time
using traces, memory, validation, and persistent artifacts. The implementations differ at the
layer where evolution happens.

OMEN's current improvement mechanism is source-level self-modification. The agent creates a
`selfmod_plan`, applies it through `selfmod_apply`, validates with compiler/test/eval gates, and
rolls back on failure. This gives OMEN unusually deep recursive power: it can improve the
selfmod loop, eval harness, context pipeline, tool registry, and safety policy themselves.

AutoGenesis is broader and more protocol-oriented. Its implementation models tools, prompts,
agents, environments, memory systems, skills, and benchmarks as registered resources with
configuration, versions, contracts, and in several cases trainable variables. It also contains
workflow tools that can retrieve, generate, validate, test, and register tools or skills.

The useful lesson is not "replace OMEN's selfmod loop." OMEN's Rust compiler feedback, audit
events, SCP pipeline, epistemic policy, and selfmod gates are stronger for source-code evolution.
The useful lesson is that OMEN lacks a single vocabulary for non-source evolvable resources:
prompts, tool descriptions, skills, eval rubrics, model profiles, context profiles, and learned
procedures are currently scattered across independent subsystems.

This ADR defines the selective assimilation path.

---

## Decision

### 1. Add a first-class Resource Inventory

OMEN will introduce a resource inventory layer that normalizes the metadata for evolvable and
retrievable runtime resources without replacing the existing subsystems.

Initial resource kinds:

- `prompt`
- `tool`
- `skill`
- `config_profile`
- `eval`
- `memory`
- `context_artifact`
- `model_profile`
- `mcp_tool`
- `selfmod_plan`

Each resource record must carry, at minimum:

```yaml
id: string
kind: string
name: string
description: string
version: string
content_hash: string
status: active | deprecated | archived | failed_validation
source_path: string | null
schema_json: object | null
contract_text: string | null
safety_class: passive | executable | mutating | selfmod
validation_profile: string | null
created_at: rfc3339
updated_at: rfc3339
provenance_json: object
rollback_ref: string | null
```

The inventory is an index and lifecycle layer, not the authoritative storage for every resource.
For example, eval artifacts still live under `.omen/evals`, SCP artifacts still live under the
configured SCP output directory, and source changes still live in Git and selfmod plans. The
inventory points at them and gives the agent a uniform way to discover, compare, version, and
audit them.

### 2. Add skills as a lower-risk evolution target

OMEN will add a skill package format inspired by AutoGenesis and Codex skills:

```text
skill_name/
  SKILL.md
  scripts/
  resources/
  reference.md
  tests/
```

`SKILL.md` must contain frontmatter:

```yaml
---
name: example-skill
description: What the skill helps the agent do.
version: 1.0.0
safety_class: passive | executable | mutating
---
```

Skills are reusable procedures, not Rust source patches. They are appropriate for:

- recurring selfmod workflows
- domain-specific checklists
- code review rubrics
- debugging playbooks
- tool-use recipes
- project migration procedures
- benchmark-solving strategies

Skills must be registered in the resource inventory and rendered into prompt context through
the existing context assembly machinery. They must not bypass tool policy, shell policy,
selfmod gating, or epistemic policy.

### 3. Treat selected prompts and configs as evolvable variables

OMEN will introduce a typed `EvolvableVariable` abstraction for non-source resources whose
contents can be optimized without editing Rust code.

Initial variable types:

- `system_prompt_fragment`
- `router_prompt_fragment`
- `tool_description`
- `skill_content`
- `eval_rubric`
- `context_profile`
- `model_profile`
- `selfmod_guidance`

Each variable must be content-addressed, versioned, and tied to a validation profile. Updating a
variable is not an unguarded write. It must produce a candidate version, run validation, record
an audit event, and only then mark the candidate active.

This adopts AutoGenesis' "trainable variables" idea while keeping OMEN's stronger acceptance
model from ADR 0025.

### 4. Add generator workflows, but emit OMEN-native artifacts

OMEN may add generator tools for skills, plugin manifests, eval cases, and prompt/profile
variants. These generators should follow the AutoGenesis workflow shape:

1. Analyze the requested capability.
2. Search the resource inventory for an existing suitable resource.
3. Generate a new candidate only if reuse is insufficient.
4. Validate structure and safety class.
5. Run deterministic tests or dry-runs where possible.
6. Register only passing candidates.
7. Archive or discard failing candidates with diagnostics.

Generator outputs must be OMEN-native:

- skill packages under an OMEN skills directory
- YAML plugin manifests for script tools
- eval fixture files and rubrics
- prompt/config profile records
- `selfmod_plan` calls for Rust source changes

OMEN will not adopt AutoGenesis' dynamic Python class loading as a core execution model.

### 5. Preserve source-level selfmod as the only core-code mutation path

Rust source changes remain gated through:

- `selfmod_plan`
- `selfmod_apply`
- staleness checks
- validation/rollback
- semantic acceptance gates
- epistemic integrity checks
- audit events

The resource inventory and skill layer must not create a second path for modifying OMEN source
files. If a generated resource needs Rust code changes, it must produce a normal selfmod plan.

### 6. Keep audit and context assembly as OMEN-owned surfaces

AutoGenesis tracer records are useful conceptually, but OMEN's typed event stream remains the
authoritative audit surface. Resource changes must emit typed events, for example:

- `ResourceRegistered`
- `ResourceVersionCreated`
- `ResourceValidationCompleted`
- `ResourceActivated`
- `ResourceRolledBack`
- `SkillRegistered`
- `SkillExecutionRequested`
- `PromptVariableCandidateCreated`

Prompt inclusion must use OMEN's existing context artifact and prompt assembly path so that
skills and resource contracts are budgeted, deduplicated, explainable, and replayable.

---

## Non-Goals

- Replacing `selfmod_plan` / `selfmod_apply`.
- Importing AutoGenesis wholesale.
- Adding dynamic Python class loading to OMEN core.
- Making generated skills or prompts automatically trusted.
- Turning benchmark score improvements into automatic merge authority.
- Generalizing environments for trading, mobile, browser, or database tasks before OMEN has a
  concrete need for them.

---

## Rationale

### Why resource inventory first?

OMEN already has many AGP-like pieces: tool schemas, MCP catalogs, SCP artifacts, eval artifacts,
selfmod plans, memory records, model profiles, prompt fragments, and config sections. The missing
piece is not another special-purpose store. It is a shared lifecycle and discovery vocabulary.

Once resources are registered uniformly, OMEN can ask:

- What resources are active?
- Which prompt/tool/skill version produced this behavior?
- What changed between versions?
- What validation accepted this version?
- What can be rolled back?
- Which resources are safe to expose in this turn?
- Which resources should be optimized by eval feedback?

### Why skills?

Source selfmod is high leverage but expensive and risky. Many improvements are procedural rather
than architectural. A skill can teach the agent a better workflow without recompiling OMEN:

- "How to perform a selfmod debugging cycle."
- "How to review a generated plugin manifest."
- "How to triage eval failures."
- "How to inspect a new external codebase."

This gives OMEN a middle layer between memory facts and source code mutation.

### Why not dynamic runtime code loading?

AutoGenesis' dynamic loading fits Python. OMEN's advantage is the opposite: a compiled Rust
codebase, compiler diagnostics, explicit tool schemas, and a narrow mutation gateway. Dynamic
runtime code loading would weaken those properties and increase the safety surface.

OMEN can still support generated script plugins, but they must be registered as resources with
schemas, safety classes, shell policy, and validation results.

---

## Implementation Plan

### Phase 1: Inventory schema and read-only indexing

- Add `src/app_core/resource_inventory.rs`.
- Add SQLite/Postgres tables for resource records and resource versions.
- Index existing resources without changing behavior:
  - built-in tools
  - MCP tools
  - selfmod plans
  - eval definitions and latest eval artifacts
  - SCP artifacts
  - model profiles
  - configured prompt/system prompt files
- Add CLI/tool read APIs:
  - `resource_list`
  - `resource_get`
  - `resource_versions`
  - `resource_diff` where content is available

### Phase 2: Skill registry

- Add skill package discovery from a configured skills directory.
- Register skills as `kind=skill` resources.
- Render selected skill summaries as context artifacts.
- Add validation:
  - required `SKILL.md`
  - frontmatter parse
  - no absolute executable paths unless explicitly approved
  - scripts/resources listed and bounded
  - safety class assigned
- Add tests for discovery, versioning, context rendering, and rejection cases.

### Phase 3: Prompt/config variable candidates

- Add `EvolvableVariable` records for selected prompt and config fragments.
- Add candidate creation APIs that write inactive versions.
- Add validation profiles:
  - prompt syntax and required marker preservation
  - epistemic marker preservation
  - router/selfmod workflow marker preservation
  - eval replay on affected behavior where available
- Activation must be explicit and audited.

### Phase 4: Generator workflows

- Add generator tools for:
  - `skill_generate`
  - `plugin_manifest_generate`
  - `eval_case_generate`
  - `prompt_variant_generate`
- Generator tools must search first, generate second, validate third, register last.
- Generator output must never directly edit Rust source outside the selfmod plan/apply path.

### Phase 5: Eval-driven optimization loop

- Connect eval/analyzer output to resource candidate generation.
- Allow bounded variant search over non-source variables.
- Require replayable eval artifacts before activation.
- Use ADR 0025 acceptance status vocabulary for final summaries.

---

## Success Criteria

- OMEN can list active tools, MCP tools, evals, SCP artifacts, model profiles, selfmod plans, and
  skills through one resource inventory API.
- Every registered resource has a content hash, version, status, provenance, and safety class.
- A skill package can be added, validated, registered, rendered into prompt context, and archived
  without touching Rust source.
- Prompt/config variable updates create inactive candidates first and cannot silently overwrite
  active behavior.
- Generated skills or plugins that fail validation are recorded as failed candidates, not active
  resources.
- Any Rust source change proposed by a generator still goes through `selfmod_plan` and
  `selfmod_apply`.
- The audit log can answer: "Which resource versions were active for this turn?"

---

## Risks

- **Registry sprawl:** A universal resource inventory can become a dumping ground. Mitigation:
  keep authoritative storage in existing subsystems and use inventory as lifecycle metadata.
- **Prompt bloat:** Skills and resource contracts can flood context. Mitigation: route them through
  context artifacts with budgets, dedup, and explainability.
- **False confidence:** Versioned resources may look safer than they are. Mitigation: inactive
  candidates by default, validation profiles, and ADR 0025 acceptance status.
- **Second mutation path:** Generator tools could become an ungated edit route. Mitigation:
  hard rule that Rust source changes must emit selfmod plans only.
- **Over-abstraction:** AGP vocabulary can obscure concrete failures. Mitigation: preserve OMEN's
  artifact-first evals, compiler diagnostics, and audit events as the source of truth.

---

## Implementation Notes

- 2026-04-20: ADR created after source-level comparison of `repos/AutoGenesis/` and OMEN.
  AutoGenesis contributes the resource/version/skill/trainable-variable abstraction. OMEN keeps
  its source-level selfmod gate, Rust validation model, SCP pipeline, and epistemic safety layer.
