# OMEN Research Scan

Generated: 2026-04-13  
Cutoff used: papers submitted/posted on or after 2026-03-25  
Target hardware: single NVIDIA RTX 3090, 24 GB VRAM  

## Scope

This scan is tuned to OMEN as it exists in this repository: a Rust-based self-modifying agent/runtime with event-sourced state, guarded selfmod, graph/context memory, eval/analyzer loops, and staged multi-agent workflows.

I used two filters:

1. `Recency`: no older than 2026-03-25.
2. `Practicality`: implementable or at least prototypeable on a single RTX 3090.

Important note: hardware-feasibility judgments below are my inference from the papers plus OMEN's current architecture, not always a direct claim by the authors.

## Executive Take

The highest-value work for OMEN right now is not "train a bigger model." It is:

- uncertainty-gated escalation between cheap and expensive models
- explicit runtime structure for reflection instead of burying everything inside one LLM loop
- memory systems that forget and reactivate selectively
- hierarchical multi-agent organization with compliance/review layers
- client-side optimization of which model/tool goes in which pipeline stage
- better evals for code editing, because current benchmarks under-measure real edit work

If I had to prioritize only five immediate OMEN experiments on a 3090, they would be:

1. ReDAct-style uncertainty-gated model deferral
2. AgentOpt-style stage-by-stage model assignment search
3. Externalized reflective runtime for selfmod and eval loops
4. Oblivion-style decay/reactivation memory control in the context pipeline
5. Edit-benchmark redesign based on `Edit, But Verify`

## A. Highest-Value OMEN-Relevant Research

### 1. ReDAct: Uncertainty-Aware Deferral for LLM Agents

- Date: 2026-04-08
- Source: https://arxiv.org/abs/2604.07036
- Why it matters:
  ReDAct uses a small default model and only defers decisions to a larger model when predictive uncertainty crosses a calibrated threshold. The paper reports that deferring about 15% of decisions can match always-using-the-large-model quality in their environments while cutting cost.
- Why this maps to OMEN:
  OMEN already has model/provider abstraction and model load/unload logic. That makes it unusually well-positioned to test uncertainty-gated escalation on a 3090.
- 3090 feasibility:
  High. This is primarily an orchestration/runtime change, not a large training job.
- Best OMEN adaptation:
  Add uncertainty gates to:
  - `selfmod_plan`
  - patch-selection / review steps
  - evaluator/analyzer runs
  - long-horizon agent turns when tool-call risk is high
- Concrete experiment:
  Run a small local model by default and escalate to a larger local or remote model only when:
  - structured output confidence is low
  - hunk alignment confidence is low
  - validation likelihood is low
  - a safety-sensitive tool action is pending
- Priority:
  Very high

### 2. AgentOpt v0.1 Technical Report: Client-Side Optimization for LLM-Based Agent

- Date: 2026-04-07
- Source: https://arxiv.org/abs/2604.06296
- Why it matters:
  The paper frames agent optimization as a client-side resource-allocation problem: model choice, local tools, and API budget per stage. They report large cost gaps between poor and good model assignments and show that search can recover near-optimal assignments with much less evaluation budget than brute force.
- Why this maps to OMEN:
  OMEN already has distinct stages: planning, tool selection, selfmod planning, validation, analyzer, summarization, graph retrieval, and UI-facing response generation.
- 3090 feasibility:
  High. This is exactly the kind of bounded search a consumer-GPU setup can run.
- Best OMEN adaptation:
  Treat OMEN as a staged pipeline and search over:
  - planner model
  - reviewer/verifier model
  - summarizer model
  - analyzer model
  - retrieval depth / context size
  - local-vs-remote fallback policy
- Concrete experiment:
  Store per-stage metrics in eval artifacts and run a bounded search over stage assignments against `EXP_001` and future evals.
- Priority:
  Very high

### 3. How Much LLM Does a Self-Revising Agent Actually Need?

- Date: 2026-04-08 / revised 2026-04-09
- Source: https://arxiv.org/abs/2604.07236
- Why it matters:
  This paper is unusually close to OMEN's core question. It externalizes agent state, confidence, guarded actions, and hypothetical transitions into runtime structure and then measures how much the LLM actually contributes on top of that structure.
- Why this maps to OMEN:
  OMEN is already audit-first and event-sourced. The paper's declared reflective runtime is conceptually aligned with ARCHON and with your existing desire to make selfmod failures inspectable rather than latent.
- 3090 feasibility:
  High. Mostly architecture/runtime work.
- Best OMEN adaptation:
  Represent reflection explicitly as first-class runtime state:
  - predictions
  - confidence
  - hypothetical next states
  - guarded action candidates
  - revision triggers
- Concrete experiment:
  Compare four OMEN modes:
  - minimal baseline
  - explicit world-model/planning only
  - symbolic reflection without extra LLM calls
  - sparse LLM revision on top
- Why this is strategically important:
  It can tell you whether OMEN needs more model or more structure.
- Priority:
  Very high

### 4. Oblivion: Self-Adaptive Agentic Memory Control through Decay-Driven Activation

- Date: 2026-03-31
- Source: https://arxiv.org/abs/2604.00131
- Why it matters:
  Oblivion treats forgetting as controlled decay in accessibility instead of deletion, and separates memory decisions into read and write paths.
- Why this maps to OMEN:
  OMEN already has context compaction, summaries, graph memory, and deterministic context injection. Oblivion is a direct design prompt for making memory access conditional instead of always-on.
- 3090 feasibility:
  High. No large-scale training is required for a first implementation.
- Best OMEN adaptation:
  Add memory accessibility scores to:
  - session summaries
  - graph facts
  - prior selfmod failures
  - tool-result memories
- Concrete experiment:
  Use:
  - uncertainty to decide whether to consult memory
  - reinforcement on memories that actually helped a successful turn
  - decay on low-value memories
  - separate "persistent strategy memory" from "ephemeral situational memory"
- Priority:
  Very high

### 5. OrgAgent: Organize Your Multi-Agent System like a Company

- Date: 2026-04-01
- Source: https://arxiv.org/abs/2604.01020
- Why it matters:
  OrgAgent reports that company-style hierarchy improves reasoning and often reduces token use versus flat collaboration. Their layers are governance, execution, and compliance.
- Why this maps to OMEN:
  OMEN ADR 0013 already trends this way with Supervisor, Specialist, Verifier. This paper gives a sharper organizational template.
- 3090 feasibility:
  High, because OMEN's multi-agent baseline is already serial and single-GPU friendly.
- Best OMEN adaptation:
  Formalize three persistent roles:
  - Governance: task decomposition, budget allocation, eval choice
  - Execution: implementation/search/tool use
  - Compliance: guardrails, benchmark checks, final accept/reject
- Concrete experiment:
  Use governance only for task framing and candidate budget, execution for coding, compliance for final validation and policy checks.
- Priority:
  High

### 6. Edit, But Verify: An Empirical Audit of Instructed Code-Editing Benchmarks

- Date: 2026-04-06
- Source: https://arxiv.org/abs/2604.05100
- Why it matters:
  This is directly relevant to OMEN's benchmark strategy. The paper argues current edit benchmarks under-represent real editing work, over-index on Python, miss frontend/backend/documentation/maintenance edits, and sometimes conflate benchmark flaws with model flaws.
- Why this maps to OMEN:
  OMEN's core problem is surgical editing in a live codebase. This paper is a warning not to overfit conclusions to narrow editing benchmarks.
- 3090 feasibility:
  High. This is eval-design work.
- Best OMEN adaptation:
  Expand OMEN evals to include:
  - documentation edits
  - maintenance / refactor edits
  - UI/frontend edits
  - multi-file edits with realistic sparse tests
  - fail-before/pass-after checks plus coverage checks
- Concrete experiment:
  Build an OMEN-native edit benchmark from your own real tasks and classify each by intent, language surface, test detectability, and architectural depth.
- Priority:
  High

### 7. Gemma 4, Phi-4, and Qwen3: Accuracy-Efficiency Tradeoffs in Dense and MoE Reasoning Language Models

- Date: 2026-04-08
- Source: https://arxiv.org/abs/2604.07035
- Why it matters:
  This is one of the few very recent papers explicitly reporting accuracy, latency, and peak VRAM together under realistic prompting. The most immediately useful hardware result is that Gemma-4-E4B hit the best weighted accuracy in their study at about 14.9 GB mean VRAM, while Gemma-4-26B-A4B was much heavier at about 48.1 GB.
- Why this maps to OMEN:
  You are explicitly constrained by a 24 GB card. This paper gives fresh evidence for where the practical operating points may be.
- 3090 feasibility:
  Immediate for the smaller operating points; not feasible for the 48 GB class without offload.
- Best OMEN adaptation:
  Use this as a shortlist guide for:
  - cheap default planner/reviewer models
  - prompt-policy experiments per task
  - MoE vs dense tradeoff testing in OMEN's actual workloads
- Concrete experiment:
  Benchmark on OMEN tasks, not just generic reasoning, and record:
  - pass rate
  - diff validity
  - tool-call validity
  - turnaround time
  - VRAM
- Priority:
  High

### 8. GrandCode: Achieving Grandmaster Level in Competitive Programming via Agentic Reinforcement Learning

- Date: 2026-04-03
- Source: https://arxiv.org/abs/2604.02721
- Why it matters:
  GrandCode is a strong signal that specialized agent modules plus RL-style improvement can produce major gains on coding tasks. The key architectural lesson is the modular roster: hypothesis proposer, solver, test generator, summarizer, etc.
- Why this maps to OMEN:
  OMEN already has the beginnings of this decomposition in ADR 0013 and ADR 0012.
- 3090 feasibility:
  Partial. Full reproduction or post-training is not realistic on a single 3090. But structural adaptation is.
- Best OMEN adaptation:
  Import the module split, not the full training recipe:
  - hypothesis proposer
  - patch constructor
  - test / invariant generator
  - summarizer / analyzer
  - final selector
- Concrete experiment:
  Use the modular stack in inference-only mode first, then later add lightweight fine-tuning or reward shaping only if storage/compute expands.
- Priority:
  Medium-high

## B. Best Near-Term OMEN Implementation Roadmap

### Phase 1: Can be prototyped now on a 3090

1. ReDAct-style escalation gate
2. AgentOpt-style model assignment search
3. External reflective runtime
4. Oblivion-style decay/reactivation memory
5. OrgAgent-style governance/execution/compliance split

### Phase 2: Eval hardening

1. Replace narrow edit benchmarks with OMEN-native edit suites
2. Record uncertainty, escalation, memory hits, and review outcomes in eval artifacts
3. Score not only pass/fail but:
   - patch surgicality
   - tool-call precision
   - false-positive reviewer rejects
   - cost and latency

### Phase 3: Higher-risk / partial-fit items

1. GrandCode-style module roster
2. Selective RL or lightweight adaptation later
3. Task-specific model portfolio tuned by empirical evals

## C. Cross-Domain Research That Could Be Creatively Adapted to OMEN

Note: for several biology/neuroscience items, the official bioRxiv archive entry was accessible but the paper page itself returned `403` through this browser. Where that happened, I used official archive metadata plus an accessible preprint mirror that states it imported the abstract from bioRxiv.

### 1. The Computational and Neural Basis of Zero-Shot Control in Dynamic Pursuit

- Posted: 2026-04-01
- Discovery/abstract source: https://sciencecast.org/casts/mh5s7akufx6g
- Official archive metadata trail: bioRxiv April 2026 archive entry for DOI `10.64898/2026.03.30.715455`
- What the paper says:
  The abstract proposes three minimal motifs for flexible zero-shot control: relational structure, spotlight attention, and affordance computation. Their model transfers across novel pursuit scenarios without retraining.
- OMEN adaptation:
  This is an excellent template for selfmod and planning:
  - relational structure -> use graph/context edges explicitly during planning
  - spotlight attention -> focus only on the most action-relevant files/symbols
  - affordance computation -> compute which tools/patches are actually legal and useful before generation
- Why it matters:
  It suggests OMEN should do more explicit control-structure computation before asking the LLM to improvise.

### 2. Low-dimensional latent spaces identify the functional structure of individual behavioral phenotypes

- Posted: 2026-04-01
- Discovery/abstract source: https://www.lifescience.net/preprints/13149/low-dimensional-latent-spaces-identify-the-functio/
- Official archive metadata trail: bioRxiv April 2026 archive entry for DOI `10.64898/2026.03.29.715160`
- What the paper says:
  The abstract reports that stable low-dimensional embeddings can capture major individual strategic variation, including interpretable axes like risk-taking and social cohesion.
- OMEN adaptation:
  Give OMEN agents or modes a compact latent "behavior phenotype" instead of only prompt text:
  - risk appetite
  - exploration vs exploitation
  - reviewer strictness
  - compression aggressiveness
  - tool conservatism
- Why it matters:
  This could make multi-agent behavior tunable, composable, and measurable without hard-coding dozens of brittle role prompts.

### 3. Local interaction networks reconstructed from global biodiversity data improve pollinator restoration decision making

- Posted: 2026-04-01
- Discovery/abstract source: https://www.lifescience.net/preprints/13112/local-interaction-networks-reconstructed-from-glob/
- Official archive metadata trail: bioRxiv April 2026 archive entry for DOI `10.64898/2026.03.30.715389`
- What the paper says:
  The abstract describes NECTAR, which uses broad heterogeneous data to infer local interaction networks and then generate locally useful recommendations.
- OMEN adaptation:
  This is a strong analogy for using global codebase knowledge to build task-local decision graphs:
  - global graph = whole repo / docs / past failures
  - local network = files, symbols, tests, and tools relevant to one task
  - restoration recommendation = recommended patch/test/review bundle
- Why it matters:
  OMEN should probably not query "the whole graph" directly. It should reconstruct a task-local interaction network first.

### 4. Neural Responses to Unexpected Stimulus Repetitions and Omissions in Auditory Cortex Provide Mixed Evidence for Predictive Coding

- Posted: 2026-04-01
- Discovery/abstract source: https://sciencecast.org/casts/39dyikulws5c
- Official archive metadata trail: bioRxiv April 2026 archive entry for DOI `10.64898/2026.03.30.715297`
- What the paper says:
  The abstract argues that omission responses fit predictive coding only partially; some expected effects do not show up uniformly.
- OMEN adaptation:
  Use this as a warning against overly pure predictive-coding abstractions in agent design. In practice:
  - treat prediction error as one signal, not the whole control law
  - separate omission/error signals from ordinary mismatch signals
  - do not assume every failure is best handled by the same "surprise minimization" loop
- Why it matters:
  For OMEN, not all bad outputs are the same. Missing an expected tool action, proposing a wrong hunk, and hallucinating a symbol should probably trigger different correction policies.

### 5. Watchlist: Towards a mechanistic understanding of collective escape in starlings

- Posted: 2026-04-01
- Official archive metadata trail: bioRxiv April 2026 archive entry for DOI `10.1101/2024.10.27.620514`
- Note:
  I could confirm the title/date from the official archive, but I could not fetch the full abstract through this browser.
- Why it is still worth watching:
  Even from the title alone, it is directly relevant to swarm-style OMEN adaptations:
  - fast local signal propagation
  - decentralized threat/evasion coordination
  - escape-wave-like cascades through a group
- OMEN adaptation idea:
  Use local "danger" signals in multi-agent workflows so that one agent's confidence collapse, benchmark failure, or safety hit can rapidly propagate to neighboring roles without central recomputation.

## D. Most Actionable Synthesis for OMEN

### Design direction that looks strongest right now

The literature cluster since 2026-03-25 points toward an OMEN that is:

- structurally explicit rather than purely prompt-driven
- uncertainty-aware rather than one-model-does-everything
- memory-selective rather than always-retrieve
- hierarchically organized rather than flat multi-agent
- benchmarked on real edit work rather than narrow Python patch tasks

### Recommended concrete builds

1. `uncertainty_gate`
   Route low-risk turns through a cheap local model and escalate only when uncertainty or safety risk spikes.

2. `reflective_runtime`
   Persist predictions, confidence, hypothetical next states, and revision candidates as auditable state.

3. `decay_memory`
   Add read/write memory control with decay, reinforcement, and reactivation in the context pipeline.

4. `org_roles`
   Lock OMEN into Governance / Execution / Compliance roles for selfmod and external-codebase work.

5. `omen_edit_bench_v2`
   Build a benchmark suite from real OMEN tasks: maintenance edits, UI edits, docs edits, guardrail edits, graph/context changes, and evaluator changes.

## E. Suggested First Experiments

### Best first 3

1. ReDAct-style escalation on `selfmod_plan`
   Success metric: lower token cost without worse pass rate.

2. Oblivion-style memory access control on context injection
   Success metric: less context bloat, better long-session precision.

3. OrgAgent-style compliance role on selfmod apply/review
   Success metric: fewer bad plans reaching validation.

### Best first benchmark additions

1. small multi-file maintenance edit
2. UI state-sync edit
3. docs + code consistency edit
4. graph-memory retrieval/edit task
5. failure-analysis-and-fix task using prior artifact history

## Sources

### OMEN-relevant primary sources

- ReDAct: https://arxiv.org/abs/2604.07036
- AgentOpt: https://arxiv.org/abs/2604.06296
- How Much LLM Does a Self-Revising Agent Actually Need?: https://arxiv.org/abs/2604.07236
- Oblivion: https://arxiv.org/abs/2604.00131
- OrgAgent: https://arxiv.org/abs/2604.01020
- Edit, But Verify: https://arxiv.org/abs/2604.05100
- Gemma 4 / Phi-4 / Qwen3 tradeoffs: https://arxiv.org/abs/2604.07035
- GrandCode: https://arxiv.org/abs/2604.02721

### Cross-domain sources

- Zero-shot control in dynamic pursuit: https://sciencecast.org/casts/mh5s7akufx6g
- Behavioral phenotype latent spaces: https://www.lifescience.net/preprints/13149/low-dimensional-latent-spaces-identify-the-functio/
- Local interaction networks / pollinator restoration: https://www.lifescience.net/preprints/13112/local-interaction-networks-reconstructed-from-glob/
- Predictive coding mixed evidence: https://sciencecast.org/casts/39dyikulws5c
- Official bioRxiv archive index used for date/title verification:
  - https://connect.biorxiv.org/archive/index.php
  - https://connect.biorxiv.org/archive/2026-04

## Limitations

- Some biology/neuroscience preprint pages on bioRxiv returned `403` in this browser. For those items, I verified title/date via the official bioRxiv archive and used accessible mirrors for abstracts.
- I intentionally filtered out several interesting papers because their submission/post date was before 2026-03-25, even if they were otherwise relevant.
- "Implementable on a 3090" means "prototypeable within OMEN's current architecture," not necessarily "fully reproduce the paper's training regime."
