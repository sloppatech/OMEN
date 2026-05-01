# Autogenesis AGP vs OMEN Review (2026-04-18)

Reviewed by: Codex  
Status: **Informational**

---

## Summary

This review compares arXiv:2604.15034 v1, "Autogenesis: A Self-Evolving Agent Protocol,"
submitted 2026-04-16, against the current OMEN project state.

Autogenesis is a protocol/generalized-system proposal. OMEN is a concrete Rust TUI
self-modification harness with audit, guardrails, evals, and local-first constraints.

Bottom line: OMEN is closer to Autogenesis than a normal coding-agent project. It already has
many of the safety and observability primitives AGP argues for: explicit state/effects,
audit-first operation, plan/apply separation, validation gates, rollback, context artifacts, eval
artifacts, and bounded search. The main divergence is abstraction level. Autogenesis defines a
general RSPL/SEPL protocol for evolvable resources; OMEN implements a concrete, failure-driven
selfmod loop primarily around source-code edits.

Primary sources:

- Autogenesis abstract: <https://arxiv.org/abs/2604.15034>
- Autogenesis PDF: <https://arxiv.org/pdf/2604.15034>
- OMEN architecture: `README_AI_GEN.md`
- Selfmod guardrails: `adr/0005-phase-5-self-modification-surgicality-and-llm-ergonomics.md`
- Eval loop: `adr/0012-eval-harness-analyzer-and-variant-search.md`

---

## Comparison Table

| Axis | Autogenesis / AGP paper | OMEN current project | Similarity | Divergence |
|---|---|---|---|---|
| Core goal | Defines AGP as a two-layer protocol for self-evolving agents: RSPL for evolvable resources, SEPL for the evolution loop. | OMEN is explicitly a self-modification LLM agent harness for studying local LLM code edits and failures. See `README.md` and `README_AI_GEN.md`. | Both are about traceable, safer self-evolving or self-modifying agent systems. | AGP is protocol-first and general; OMEN is implementation-first and empirical, focused on Rust codebase self-modification. |
| Resource model | RSPL treats prompts, agents, tools, environments, and memory as versioned registered resources with lifecycle, state, and interfaces. | OMEN has tools, memory/docs, SCPs, model/provider config, eval artifacts, and selfmod plans, but not one universal RSPL registry for all five resource kinds. | OMEN has many RSPL-like pieces: typed tools, memory/docs retrieval, context artifacts, version-ish hashes, persisted plans. | OMEN resources are separate subsystems, not normalized into a single protocol registration record with lifecycle APIs. |
| "What evolves" vs "how it evolves" | AGP explicitly decouples evolvable substrate from evolution logic. | OMEN separates plan creation from apply/validation: `selfmod_plan` records intent, changes, impact, and validation without modifying the repo; `selfmod_apply` mutates with validation and rollback. | Strong conceptual match. | OMEN's decoupling is mainly around source-code patches, not arbitrary prompt/agent/tool/environment/memory resources. |
| Evolution loop | SEPL formalizes Reflect -> Select -> Improve -> Evaluate -> Commit. | OMEN's loop is intent plan -> impact analysis -> validation plan -> apply -> rollback or persist; ADR 0005 also maps compiler/test feedback into reflection. | OMEN implements a practical subset of SEPL for code patches. | Reflection and selection are mostly emergent LLM behavior plus prompts, not first-class typed operators with formal interfaces. |
| Safety and rollback | Paper emphasizes auditability, rollback, version lineage, and conditional commit. | OMEN has staleness checks, validation commands, rollback on failure, git worktree strategy, and plan status persisted as `planned`, `applied`, or `rolled_back`. | Very close in spirit; OMEN is concrete and operational here. | AGP's version lineage is resource-wide; OMEN's rollback/versioning is patch-plan oriented and relies partly on git and file hashes. |
| Audit and traces | AGP includes a tracer module capturing inputs, outputs, decisions, and tool interactions for debugging and improvement. | ARCHON is audit-first: events and commands are logged; selfmod metadata includes intent, SCP hash, impact, and validation commands. | Strong match. | OMEN's audit is tied to app events/tooling, not a protocol-standard trace format consumable by arbitrary AGP optimizers. |
| Agent architecture | AGS uses an agent bus with orchestrator, planner, specialized subagents, concurrent execution, tool generator, and analyzer. | OMEN's ARCHON loop uses EventBus, ArchonManager, CommandBus, reducers, and tool orchestration. | Both use a bus/control-plane architecture to avoid monolithic hidden state. | OMEN is mainly a single app/agent harness with optional multi-agent selfmod candidate selection, not a full multi-agent task network. |
| Tool evolution | AGS evolves tools by retrieving from a managed tool registry, refining source on errors, or synthesizing new tools. | OMEN can modify its own tool code through gated selfmod, and direct mutation tools are hidden when selfmod is enabled. | Similar direction: tools are editable capability surfaces. | OMEN does not yet look like an autonomous tool-generator registry that creates and registers reusable tools as versioned resources during normal task execution. |
| Context and memory | RSPL has memory as a first-class resource; AGS agents retrieve prompt/tool/memory resources semantically. | OMEN has SCPs, graph/context pipeline, `ContextArtifact`, seen-set/dedup, docs/memory retrieval, and budgeted context assembly. | OMEN is actually more detailed on context-packing mechanics. | AGP's memory is part of a uniform resource substrate; OMEN's context system is optimized for coding-agent context sufficiency rather than general protocol portability. |
| Evaluation | Paper evaluates AGS on GPQA, AIME, GAIA, and LeetCode-like coding tasks, reporting benchmark improvements. | OMEN has local eval IDs for menu toggle, tool-call quality, docs retrieval relevance, code synthesis correctness, sycophancy guard, verifier parsing, plus SUITE_101. | Both treat evaluation as the gate for improvement. | AGP reports broad external benchmark results; OMEN evals are narrower, local, behavioral, and artifact-first. |
| Commit policy | SEPL commit accepts candidates only when performance improves or safety invariants hold. | OMEN explicitly refuses auto-merging based on score alone and keeps variant search bounded; validation is compile/test/eval artifact based. | Shared "do not blindly mutate" principle. | OMEN is more conservative: it privileges replayability and human-inspectable artifacts over autonomous performance monotonicity. |
| Versioning | AGP calls for resource versions, branching, diffing, rollback, and immutable snapshots. | OMEN stores selfmod plans with `scp_hash`, `old_hash`, changes JSON, validation JSON, status, and apply metadata. | Similar primitives exist for code changes. | OMEN lacks generalized semantic versions per prompt/tool/memory resource; versioning is patch and artifact oriented. |
| Human/operator stance | AGP frames a general protocol for sustained autonomous adaptation. | OMEN repeatedly emphasizes experimental status, local-first constraints, failure taxonomy, and studying what breaks. | Both care about safe evolution. | OMEN is much more skeptical and failure-driven; AGP is more aspirational and benchmark/result driven. |
| Protocol interoperability | AGP positions itself relative to MCP/A2A and proposes a broader mutation/lifecycle protocol. | OMEN supports built-ins, YAML plugins, and MCP-style tool integration but does not expose AGP/RSPL/SEPL as an external standard. | OMEN could be mapped to AGP concepts. | It is not currently an AGP implementation; it would need explicit resource records, lifecycle APIs, and operator interfaces. |

---

## Key Takeaways

### 1. OMEN already implements the hard practical core of AGP-like safety

The strongest overlap is not in nomenclature. It is in the operational substrate:

- source mutations are gated through `selfmod_plan` and `selfmod_apply`
- plans include intent, impact, diff preview, validation, and status
- apply has staleness checks, validation commands, rollback, and git-worktree isolation
- ARCHON provides explicit commands, events, reducer state, and audit logging
- eval artifacts and analyzer outputs are persisted for replay and comparison

This is the concrete part that many protocol papers leave abstract.

### 2. OMEN is not a generalized AGP implementation yet

OMEN does not currently expose a uniform resource substrate over prompts, agents, tools,
environments, and memory. It has independent subsystems that correspond to those ideas, but no
single `ResourceRegistrationRecord` equivalent with lifecycle, version, contract, and update APIs.

If OMEN wanted to move toward AGP compatibility, the next architectural step would not be another
selfmod tool. It would be a resource inventory layer that can register and version:

- prompts/system instructions
- tool definitions and schemas
- memory/docs/context artifacts
- model/provider/runtime profiles
- eval objectives and analyzer outputs

### 3. OMEN is more conservative than AGP on autonomous commit

AGP describes conditional commit based on evaluation and safety invariants. OMEN's ADR 0012
explicitly avoids auto-merging selfmod changes based on score alone. This is a defensible
divergence. OMEN is optimized for local, inspectable, failure-aware selfmod experiments rather
than broad autonomous optimization.

### 4. OMEN's context system is unusually mature relative to the paper

AGP names memory as a resource and describes semantic retrieval in the agent system. OMEN goes
deeper on coding-agent context mechanics: SCPs, graph planning, artifact hashing, dedup, budgeted
assembly, compressed command output, and context explainability. This is one area where OMEN is
more implementation-specific and arguably more advanced than the paper's high-level abstraction.

### 5. The biggest missing AGP concept is first-class evolvable variables

AGP's SEPL lifts resources into an evolvable variable set with learnability masks. OMEN has
implicit evolvable surfaces, but they are not declared as a typed variable set. That matters
because it makes it harder to apply one optimizer consistently across prompts, tools, configs,
memory, and eval goals.

---

## Practical Mapping

| AGP concept | Closest OMEN equivalent | Gap |
|---|---|---|
| RSPL resource entity | Tool schemas, SCPs, docs/memory records, selfmod plans, config | No unified resource tuple or lifecycle API |
| Registration record | `selfmod_inventory::SelfModPlan`, eval `result.json`, SCP inventory | Records are subsystem-specific |
| Context manager | `ToolRegistry`, docs/memory stores, SCP/context pipeline, eval harness | No common manager interface |
| Version manager | Git, file hashes, SCP hashes, eval scoring versions, selfmod status | No resource-wide version lineage |
| Tracer | ARCHON audit log and tool/audit events | Not standardized as SEPL trace space |
| Reflect | LLM reasoning over errors, ADR 0005 reflection framing, analyzer outputs | Not a typed operator |
| Select | LLM-generated `selfmod_plan` calls, MoA selfmod candidate selection | Not a generalized proposal API |
| Improve | `selfmod_apply` provisional mutation | Mostly code/file oriented |
| Evaluate | `cargo test`, compile/lint, eval harness, SUITE_101 | Narrow local evals, not broad task benchmarks |
| Commit | Plan status update to applied or rolled_back | Conservative, no score-only auto-merge |

---

## Conclusion

OMEN can be read as a concrete, local-first, Rust-specific partial implementation of the design
pressure that Autogenesis formalizes. It shares the important instincts: explicit resources,
controlled mutation, auditability, rollback, evaluation gates, and closed-loop improvement.

The divergence is productive. Autogenesis contributes the missing abstraction: a uniform
protocol layer over all evolvable resources. OMEN contributes the grounded engineering reality:
diff-generation failure modes, validation circularity, context sufficiency, model autonomy
limits, and the need for conservative gates before trusting self-evolution.

If OMEN were to assimilate the paper, the most useful move would be to introduce an
AGP-inspired resource inventory and operator vocabulary without weakening OMEN's existing
guardrails. Treat RSPL/SEPL as a naming and normalization layer over what OMEN already does,
not as a reason to make autonomous mutation broader or less gated.
