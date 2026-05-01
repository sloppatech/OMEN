# Papers Used and Considered (OMEN / ARCHON)

This file is a **research index** for OMEN/ARCHON.

- It lists **every paper / article / doc link** that appears under `research/` (including links listed in `research/PHASE_4_RESEARCH.md`).
- For each item, it records **what we were considering**, **what we used/implemented**, and **why it was not implemented (yet)** where applicable.
- This is intentionally separate from crate attribution (see `Cargo.toml`) and code-port attribution (see `CODE_SOURCES.md`).

> Note: OMEN is developed “local-first”. Many research items are logged as *candidates* even when not yet fully read/implemented, because they guided Phase planning.

---

## Legend

- **Implemented**: there is a concrete code artifact in this repo that corresponds to the idea.
- **Partially implemented**: some supporting infrastructure exists; the full paper proposal is not implemented.
- **Considered**: captured as an idea/reference; not implemented.
- **Not considered / Out of scope**: link exists in `research/`, but it does not materially relate to OMEN/ARCHON goals (or was a tangent list).

---

## Items with Known Implementation in OMEN

### Circular Reasoning: Understanding Self-Reinforcing Loops in Large Reasoning Models (arXiv:2601.05693v1)

- Link (saved HTML): https://arxiv.org/html/2601.05693v1
- Link (abstract): https://arxiv.org/abs/2601.05693v1
- Status: **Implemented**
- What we took from it:
  - Treat “reasoning loops” as a first-class failure mode and add explicit guardrails.
- Where it shows up:
  - `src/agent/session.rs` loop mitigation (max tool steps, repetition/cycle detection, alternating A→B→A detection, consecutive failure escalation).
- Why:
  - Local models + tool loops are especially prone to “retry spirals”; we prefer deterministic stop conditions and explicit “tell the user” escalation.

---

## Function Calling / Tool-Calling Docs (Behavioral References)

These are not research papers, but they directly informed OMEN’s tool schema shape and tool-call messaging expectations.

### Mistral Docs — Function Calling

- Link (saved HTML): https://docs.mistral.ai/capabilities/function_calling
- Status: **Implemented (as reference)**
- What was considered:
  - JSON-schema tool definitions; tool-call/result formatting conventions for OpenAI-compatible APIs.
- Where it shows up:
  - Tool schemas across `src/agent/tools/**` (and tool-call handling in the LM Studio client).
- Why:
  - OMEN targets local/self-hosted inference stacks; this doc provided a concrete compatibility target.

### Qwen docs — Function Calling

- Link (saved HTML): https://qwen.readthedocs.io/en/latest/framework/function_call.html
- Status: **Considered (as reference)**
- What was considered:
  - Another OpenAI-compatible “tool calling” interpretation; schema fields and messaging conventions.
- Why not “implemented” directly:
  - This is a reference doc, not an algorithm. It is used to validate assumptions, not to copy an implementation.

---

## Phase 4 Candidate Papers (From `research/DEEPRESEARCH_CHATGPT.md`)

These were summarized in `research/DEEPRESEARCH_CHATGPT.md` as a proposed Phase 4 technology roadmap.

### AgentServe: Algorithm-System Co-Design for Efficient Agentic AI Serving on a Consumer-Grade GPU

- Link: https://arxiv.org/pdf/2603.10342
- Status: **Considered**
- What was considered:
  - Treat prefill / resume-prefill / decode as distinct phases with different scheduling needs for agent workloads.
- Why not implemented (yet):
  - Requires changes at the serving/inference layer; OMEN currently focuses on application-layer orchestration and guardrails.

### Codebase-Memory: Tree-Sitter-Based Knowledge Graphs for LLM Code Exploration via MCP (arXiv:2603.27277v1)

- Link: https://arxiv.org/html/2603.27277v1
- Status: **Partially implemented**
- What was considered:
  - Deterministic (Tree-sitter/AST-derived) code graph memory to reduce token usage and tool calls.
- What we implemented:
  - Deterministic indexing into a persistent graph store + graph queries as tools.
- Where it shows up:
  - `src/agent/tools/index/graph_index.rs` (graph indexing)
  - `src/graphstore/*` (graph storage backends)
- What is not implemented:
  - The full “Codebase-Memory via MCP” ecosystem approach and evaluation methodology.

### Compressing Code Context for LLM-based Issue Resolution (SWE-Pruner / SWEzze family)

- Link: https://arxiv.org/html/2603.28119v1
- Status: **Considered**
- What was considered:
  - “Repair-sufficient” context pruning/compression specialized for code tasks.
- Why not implemented (yet):
  - Needs a careful integration point in OMEN’s context pipeline plus evaluation to avoid regressions (compression can easily delete the needed evidence).

### DualTune: Decoupled Fine-Tuning for On-Device Agentic Systems

- Link: https://arxiv.org/html/2510.00229v1
- Status: **Considered**
- What was considered:
  - Splitting “tool selection” vs “argument generation” as separate (possibly fine-tuned) stages.
- Why not implemented (yet):
  - OMEN is currently model-agnostic and targets local inference without requiring custom fine-tunes.

### SpIDER: Spatially Informed Dense Embedding Retrieval for Software Issue Localization

- Link: https://arxiv.org/abs/2512.16956
- Status: **Considered**
- What was considered:
  - Retrieval signals that incorporate repository structure/graph signals (not only embeddings).
- Why not implemented (yet):
  - OMEN currently prioritizes deterministic graph + FTS search; dense retrieval adds complexity and requires careful evaluation (noise can hurt).

### Memory for Autonomous LLM Agents: Mechanisms, Evaluation, and Emerging Frontiers

- Link: https://arxiv.org/html/2603.07670v1
- Status: **Considered**
- What was considered:
  - Memory as a write–manage–read loop (policies for consolidation, contradiction handling, forgetting).
- Why not implemented (yet):
  - OMEN has storage primitives (memory tiers + FTS), but policy work needs explicit product choices (decay, source attribution, conflict resolution).

### TDAD: Test-Driven Agentic Development — Reducing Code Regressions via Graph-Based Impact Analysis (arXiv:2603.17973v2)

- Link: https://arxiv.org/html/2603.17973v2
- Status: **Partially implemented**
- What was considered:
  - Expanding an “impact set” from code graph edges before editing; using that to scope validation/tests.
- What we implemented:
  - A graph-based impact expansion tool.
- Where it shows up:
  - `src/agent/tools/index/impact_analyze.rs`
- What is not implemented:
  - A full test-driven agent loop with automatic test selection/execution as a hard gate.

### ASI-EVOLVE: A Closed-Loop "AI-for-AI" Research Framework (arXiv:2603.29640, 2026)

- Link: https://arxiv.org/abs/2603.29640
- Status: **Considered / informs ADR 0006**
- What was considered:
  - A closed-loop framework cycling through learn → design → experiment → analyze,
    with the model as both the subject and operator of the research loop.
- Where it shows up:
  - ADR 0006 (ASI-Evolve Closed-Loop Eval + Analyzer) — the deferred eval harness,
    persistent analyzer role, and bounded population-style search are directly
    motivated by ASI-EVOLVE's architecture.
- What is not implemented (yet):
  - The full closed-loop: OMEN has the SML toolchain and experiment logging but lacks
    the replayable eval harness and automated analyzer required to close the loop.

---

### GEPA: Generalized Evolutionary Prompt Architecture (arXiv:2507.19457, ICLR 2026 Oral)

- Link: https://arxiv.org/abs/2507.19457
- Status: **Considered**
- What was considered:
  - Replacing sparse RL reward signals with natural language reflection over sampled
    trajectories. GEPA's finding that prompt-level reflection outperforms GRPO by up
    to 20% with 35× fewer rollouts is directly relevant to OMEN's single-GPU constraint.
- Where it shows up:
  - `selfmod_plan` "intent plan (what/why/risk)" maps to GEPA's reflection step.
  - EXP 001 produced 35+ trajectories with structured failure annotations — exactly
    the substrate GEPA requires.
- What is not implemented (yet):
  - GEPA's stochastic candidate selection requires seeding and caching before being
    applied to OMEN's safety-gated selfmod system (determinism constraint).
  - No automated reflection loop; failure analysis is currently manual (PAPER.md).

---

## Prompting / Workflow Articles (From `research/` HTML saves)

### Meta’s structured prompting technique for code review (VentureBeat article)

- Link (saved HTML): https://venturebeat.com/orchestration/metas-new-structured-prompting-technique-makes-llms-significantly-better-at
- Status: **Considered**
- What was considered:
  - Making “review” prompts more structured and inspectable to improve reliability.
- Why not implemented as a dedicated subsystem:
  - OMEN’s prompt/system structure is evolving; we apply the principle opportunistically rather than baking in a fixed “Meta format”.

---

## Phase 4 Research Link Dump (From `research/PHASE_4_RESEARCH.md`)

These are **candidate** sources captured for Phase 4 planning. Most are not yet reviewed in this repo (no local copy, no summary), but the links are kept for traceability.

> Many links include `utm_source=chatgpt.com`; those parameters are not meaningful to OMEN and can be dropped when re-copying.

### Software architecture / systematic reviews / surveys (candidates)

- Software Architecture Meets LLMs: A Systematic Literature Review (ResearchGate): https://www.researchgate.net/publication/391990413_Software_Architecture_Meets_LLMs_A_Systematic_Literature_Review
- ScienceDirect (S0164121225002493): https://www.sciencedirect.com/science/article/abs/pii/S0164121225002493
- ScienceDirect (S095058492500254X): https://www.sciencedirect.com/science/article/pii/S095058492500254X
- ScienceDirect (S0164121225002766): https://www.sciencedirect.com/science/article/pii/S0164121225002766
- ScienceDirect (S0164121224001948): https://www.sciencedirect.com/science/article/pii/S0164121224001948
- Frontiers in Computer Science (10.3389/fcomp.2025.1655469): https://www.frontiersin.org/journals/computer-science/articles/10.3389/fcomp.2025.1655469/full

Status: **Considered (candidate list)**

- What was considered:
  - Establishing an architecture “evidence base” for ARCHON design choices.
- Why not fully considered (yet):
  - Several appear paywalled / long-form survey material; they were captured first, triaged later.

### Code summarization / code comprehension (candidates)

- arXiv (2602.06671): https://arxiv.org/abs/2602.06671
- arXiv (2602.22368): https://arxiv.org/abs/2602.22368
- arXiv (2508.02611): https://arxiv.org/abs/2508.02611
- aiModels.fyi (secondary page): https://www.aimodels.fyi/papers/arxiv/llm-contribution-summarization-software-projects
- Byteable blog (secondary): https://www.byteable.ai/blog/best-llm-powered-code-comprehension-tool-2025
- aiModels.fyi (secondary page): https://www.aimodels.fyi/papers/arxiv/source-code-summarization-era-large-language-models
- aiModels.fyi (secondary page): https://www.aimodels.fyi/papers/arxiv/analyzing-performance-large-language-models-code-summarization

Status: **Considered (candidate list)**

- What was considered:
  - Whether to add “code summarization as a first-class artifact” in OMEN (docs DB, repo maps, explainable context bundles).
- Why not implemented (yet):
  - OMEN is prioritizing deterministic indexing + retrieval. Summarization is useful but can become a hallucination surface without careful source grounding.

### Misc journals (candidates)

- MDPI (2073-431X/15/2/119): https://www.mdpi.com/2073-431X/15/2/119
- MDPI Entropy (1099-4300/25/6/888): https://www.mdpi.com/1099-4300/25/6/888
- MDPI (2073-431X/15/4/226): https://www.mdpi.com/2073-431X/15/4/226
- MDPI (2504-4990/7/4/134): https://www.mdpi.com/2504-4990/7/4/134
- ScienceDirect (S2214212626000207): https://www.sciencedirect.com/science/article/pii/S2214212626000207
- ScienceDirect (S0926580525003711): https://www.sciencedirect.com/science/article/abs/pii/S0926580525003711

Status: **Considered (candidate list)**

- Why not considered (yet):
  - Not reviewed in-repo; some may not map cleanly to OMEN’s immediate engineering priorities.

### “Paper list” aggregator

- arXivCompass page: https://arxcompass.github.io/papers/llm/2025_05/papers_9.html

Status: **Considered (discovery source)**

- Why:
  - Useful for discovery, not a primary source.

### Related project (not a paper)

- Sakana AI Scientist v2 (repo): https://github.com/SakanaAI/AI-Scientist-v2

Status: **Not considered / Out of scope (for OMEN core)**

- Why:
  - Interesting as an external research automation project, but not directly relevant to OMEN’s current “local coding agent” architecture work.

---

## Tangent Paper List (From `research/ANON_108535725.txt`)

This file is a dated list (2026-04-05) of mostly **vision / VLM** papers and projects.

Status: **Not considered / Out of scope**

- Why:
  - OMEN/ARCHON is currently focused on terminal coding agent infrastructure (tool loops, indexing, memory, guardrails), not VLM benchmarking or multimodal model training.

Links preserved for traceability:

- PANDORA (zero-shot object removal): https://vdkhoi20.github.io/PANDORA
- arXiv:2603.27662: https://arxiv.org/abs/2603.27662
- arXiv:2603.27666: https://arxiv.org/abs/2603.27666
- arXiv:2603.27464: https://arxiv.org/abs/2603.27464
- arXiv:2603.28555: https://arxiv.org/abs/2603.28555
- arXiv:2603.28069: https://arxiv.org/abs/2603.28069
- arXiv:2603.29410: https://arxiv.org/abs/2603.29410
- arXiv:2604.01641: https://arxiv.org/abs/2604.01641
- arXiv:2603.27960: https://arxiv.org/abs/2603.27960
- arXiv:2603.27866: https://arxiv.org/abs/2603.27866
- arXiv:2603.27579: https://arxiv.org/abs/2603.27579
- arXiv:2603.27982: https://arxiv.org/abs/2603.27982
- arXiv:2603.27900: https://arxiv.org/abs/2603.27900
- arXiv:2603.29313: https://arxiv.org/abs/2603.29313
- arXiv:2603.27693: https://arxiv.org/abs/2603.27693
- arXiv:2604.02048: https://arxiv.org/abs/2604.02048

---

## Maintenance Notes

- When adding a new research artifact under `research/`, add it here with:
  - link, date added, status (implemented/considered), and a 1–3 line “why”.
- When a paper’s idea is implemented, update:
  - `PAPERS_USED_AND_CONSIDERED.md` (status + pointers to code)
  - `CODE_SOURCES.md` (if it materially shaped code/patterns)
