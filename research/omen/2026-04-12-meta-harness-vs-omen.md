# Meta-Harness (arXiv:2603.28052) vs OMEN

Paper: <https://arxiv.org/pdf/2603.28052>  
Date: 2026-04-12

## Executive verdict

**Implemented OMEN today:** not a Meta-Harness in the paper's strict sense. It is better described as a **self-modifying agent harness with partial closed-loop infrastructure**.

**OMEN including accepted ADR direction:** directionally yes, but still not fully there. It is closer to a **proto-meta-harness architecture** than a completed Meta-Harness.

The reason is simple: the paper's core idea is not merely "an agent with evals." It is an **outer-loop system that searches over harness code** by giving a coding-agent proposer direct filesystem access to **all prior candidate code, scores, and raw execution traces**. OMEN currently has some of the substrate for this, but not the full archive-driven harness-search loop.

## What the paper actually proposes

Meta-Harness is a **harness for optimizing harnesses**. The optimized object is not model weights; it is the surrounding code that decides:

- what to store
- what to retrieve
- what to show the model
- how state is updated across a task

The important details are:

- The proposer is a **coding agent**, not just a raw LLM prompt.
- The proposer gets **filesystem access** to prior runs, not a compressed summary.
- The stored history includes **source code, scores, and execution traces** for all prior candidates.
- The outer loop is explicitly `propose -> evaluate -> log -> repeat`.
- Search happens over **full executable harness implementations**, not just prompt strings or a narrow mutation template.
- In the paper's experiments, harnesses are task-specific programs; in practice they used **single-file Python harnesses** and a frozen base model.

This is the most important conceptual distinction: the paper treats raw prior experience as a large external resource to browse adaptively, not as something that must be summarized into a short optimization prompt.

## OMEN comparison

### OMEN as implemented today

OMEN already has several pieces that rhyme with Meta-Harness:

- guarded self-modification rather than fixed hand-only iteration
- replayable eval artifacts under `./.omen/evals/`
- analyzer output (`analysis.json`) and latest-pointer wiring
- audit/event-first architecture
- explicit cognition-base style priors through ADRs, docs, tool schemas, and structured context
- a general harness around an OpenAI-compatible model backend

But implemented OMEN still differs in decisive ways:

- The shipped eval harness is still narrow: `src/evals/mod.rs` currently exposes one eval ID, `EXP_001_menu_toggle`.
- OMEN has a small **MoA-style candidate selector** for `selfmod_plan` (`selfmod.candidate_count`). It now restricts generation to the `selfmod_plan` schema, requires exactly one tool call, and logs a structured `MoaSelectionCompleted` / `selfmod` report with retained candidate tool-call payloads and discard reasons. That improves local observability, but it is still not a full outer-loop harness archive search.
- `EvalResult.variant` exists, but current eval runs write `variant: None`; bounded variant search is specified in ADR 0012, not implemented in the current code.
- The analyzer is **single-run and heuristic**. It summarizes one `EvalResult`; it is not an archive-aware diagnosis pass over many prior candidates and their raw traces.
- OMEN does not yet maintain a first-class **candidate harness archive** where each proposed harness version is stored alongside code, scores, and execution traces for later proposer inspection.
- OMEN self-modifies a broader general-purpose agent system; it does not yet run the paper's explicit outer loop over task-specific harness candidates.

So the strict answer is:

**No, current OMEN should not be called a Meta-Harness.**  
It is a **foundation for one**.

### OMEN including accepted ADRs

If ADR 0006 and ADR 0012 are included as intended trajectory, the picture changes:

- ADR 0006 explicitly frames "OMEN improves OMEN" as a closed loop with evals, analyzer, and cognition base.
- ADR 0012 defines replayable eval artifacts, analyzer outputs, latest-pointer wiring, and bounded variant search.
- This is already much closer to the paper's outer-loop framing than a conventional coding agent.

Even then, OMEN still falls short of the paper's specific design:

- ADR 0012 defines eval/analyzer/variant-search contracts, but not yet a proposer that browses **all prior candidate code and raw traces** through a shared experience filesystem.
- OMEN still lacks the paper's strongest primitive: **archive-native credit assignment** from earlier code and traces to the next candidate harness edit.
- OMEN's loop remains more scaffolded and more safety-gated than the paper's intentionally minimal outer loop.

So the softer answer is:

**OMEN + accepted ADRs can plausibly be described as an emerging meta-harness architecture, but not yet the paper's full Meta-Harness design.**

## Side-by-side criteria

| Criterion from the paper | OMEN today | OMEN + ADRs | Assessment |
|---|---|---|---|
| Outer-loop harness optimization | Partial | Yes in intent | Not fully implemented |
| Coding-agent proposer with code-edit ability | Yes | Yes | Match |
| Replayable eval artifacts | Yes | Yes | Match |
| Analyzer output | Yes, narrow | Yes | Partial match |
| Persistent cross-run archive | Partial | Partial | Missing candidate-centric archive |
| Prior candidate code stored for later search | Not as a unified eval archive | Not specified concretely enough | Major gap |
| Raw execution traces available to proposer | Partial, scattered | Partial | Major gap |
| Search over full harness implementations | Not yet the main loop | Directionally yes | Partial |
| Variant search over candidates | Not implemented | Specified | Gap in shipped code |
| Minimal outer loop with filesystem-browsed experience | No | Not fully | Major gap |

## Where the details differ

### 1. The optimized object is different

Meta-Harness optimizes **task-specific harnesses** directly. In the paper, the harness being evolved is the main object of search.

OMEN today is a **general self-modifying agent platform**. It can evaluate itself and modify itself, but its current improvement loop is not yet centered on a dedicated archive of harness candidates.

### 2. The experience store is different

Meta-Harness stores prior candidate **code + scores + execution traces** in a filesystem specifically so the proposer can inspect them with normal developer tools.

OMEN stores eval artifacts and has audit/self-mod traces, including structured MoA selection
reports, but the pieces are still split across:

- eval artifacts
- health/audit logs
- self-mod plans and worktrees
- ADRs/docs as priors

That is not yet the same as a single proposer-oriented experience store for harness search.

### 3. The analyzer role is much weaker in OMEN today

The paper's proposer reasons over raw prior runs. That is closer to **archive-aware diagnosis** than to a shallow summary stage.

OMEN's current analyzer in `src/evals/mod.rs` is useful, but it is still a **single-result heuristic explainer**. It does not yet browse a population of prior candidates and traces to isolate causal design changes.

### 4. The search loop is different

Meta-Harness is explicitly:

1. propose harness code
2. evaluate it
3. log everything
4. repeat over the growing archive

OMEN currently has:

- self-modification
- limited multi-candidate selection for `selfmod_plan`
- eval artifacts
- analyzer summaries
- accepted plans for variant search

But these pieces have not yet been fused into a single archive-driven harness-search engine.

### 5. The safety philosophy differs

The paper's outer loop is intentionally minimal and gives the proposer broad inspection power over prior experience.

OMEN is much more explicit about:

- self-mod guardrails
- validation
- auditability
- deterministic context injection
- bounded execution surfaces

This is not a weakness. It means OMEN is optimizing for **safe self-modification infrastructure**, while the paper is optimizing for **maximally effective harness search**.

## Can OMEN be considered a Meta-Harness?

### Strict answer

No. Not today.

To deserve the label in the paper's sense, OMEN would need all of the following working together:

- a proposer whose main job is optimizing harness code
- a unified archive of prior candidate harnesses
- persistent storage of candidate source, eval scores, and raw execution traces
- a loop that reuses that archive to guide the next harness proposal

OMEN currently has only parts of that stack.

### Less strict answer

Yes, but only as shorthand for **"a system evolving toward a meta-harness"**.

That phrasing is defensible only if the distinction is kept explicit:

- **implemented OMEN** is not there yet
- **ADR-directed OMEN** is moving in that direction

## What to raid from this paper

The paper is worth raiding aggressively, but selectively.

### 1. Build a proposer-facing experience filesystem

This is the single highest-value idea.

OMEN should store each improvement candidate in a proposer-browsable directory that includes:

- candidate source snapshot
- config snapshot
- eval result
- analyzer result
- relevant raw traces
- diff against parent candidate

OMEN already has some ingredients, but they are not yet organized as a unified search archive.
The current MoA selection report is a useful seed artifact here, but it is still run-local
audit data rather than a candidate-centric archive object.

### 2. Make candidate history a first-class object

Right now OMEN's closed-loop work is framed mostly as evals and self-mod safety.

Meta-Harness suggests a better abstraction:

- a **candidate harness** should be the primary unit
- evals/analyzers should attach to that unit
- future proposers should inspect candidate history directly

This would let OMEN move from "run an eval on the current system" to "search across candidate systems."

### 3. Prefer raw traces over summary-only optimization

The paper's strongest claim is that compressed feedback often destroys exactly the information needed for harness diagnosis.

OMEN should therefore preserve raw evidence for future proposer passes:

- tool-call traces
- failure diagnostics
- context assembly traces
- validation/test output
- selected file reads and diffs

The current analyzer should remain, but as an index into richer logs, not as the only memory of a run.

### 4. Add a small CLI over the experience archive

This is directly recommended in the paper and fits OMEN well.

Useful commands would be things like:

- list top candidates
- diff two candidates
- show Pareto frontier
- show candidates with best score delta
- show failures by root-cause tag

This is more useful than dumping everything into one prompt, and it matches coding-agent workflows.

### 5. Separate cheap validation from expensive evaluation

The paper explicitly recommends lightweight validation before expensive benchmarks.

OMEN already does this reasonably well in self-mod flows, but the same principle should be formalized for harness-search candidates:

- syntax/import/interface validation first
- narrow smoke eval second
- full benchmark only for viable candidates

### 6. Make harness policy more editable as a single object

The paper evolves prompt construction, retrieval, memory, and orchestration logic together.

OMEN currently spreads these concerns across multiple subsystems and ADR-driven constraints. That is good for maintainability, but it makes outer-loop search harder.

A good compromise would be to define an explicit **editable harness policy surface** for:

- context assembly
- retrieval policy
- memory write/read rules
- state update policy
- tool-routing/orchestration behavior

Then candidate search can target that surface without requiring unconstrained rewrites of the whole codebase each time.

### 7. Archive-aware credit assignment

Meta-Harness is effectively doing harness-level credit assignment from historical failures.

OMEN should import that idea explicitly:

- track which candidate changed which harness-policy decision
- connect regressions to those decisions
- surface likely causal edits in analyzer output

That would make OMEN's analyzer materially more useful than the current single-run heuristic summary.

## What not to copy blindly

- Do not copy the paper's minimalism at the expense of OMEN's guardrails.
- Do not collapse OMEN's architecture into a single-file mutable harness just because the paper used that experimentally.
- Do not assume "more archive context" is always better; OMEN should use its deterministic context pipeline to browse the archive selectively.
- Do not let eval scores become the only target; OMEN still needs safety, reproducibility, and non-regression guarantees.

## Practical OMEN roadmap implied by this paper

If this paper is used as a raiding target, the most sensible sequence for OMEN is:

1. **Unify the experience store**  
   Candidate-centric directories with code, scores, traces, analysis, diffs.

2. **Add archive-navigation commands**  
   A small CLI or tool surface for top-k, diff, frontier, regression inspection.

3. **Promote candidate search to a first-class workflow**  
   Explicit `propose -> validate -> eval -> analyze -> archive -> select`.

4. **Upgrade the analyzer**  
   Move from single-result heuristics to archive-aware diagnosis.

5. **Expose an editable harness-policy surface**  
   So search can operate on context/retrieval/memory/orchestration policy without unconstrained repo-wide edits.

That would move OMEN from "self-modifying agent with evals" toward "Meta-Harness-style outer-loop harness optimizer."

## Bottom line

Meta-Harness is narrower and more specific than OMEN, but also more complete in one crucial dimension: it turns prior candidate code and raw traces into a searchable external memory for harness evolution.

OMEN already has the architectural instincts needed for this:

- explicit side effects
- auditable artifacts
- deterministic context machinery
- guarded self-modification
- eval/analyzer direction

What OMEN lacks is not the idea of self-improvement. It lacks the paper's **candidate-centric, filesystem-browsed, archive-driven outer loop**.

That is the main thing worth stealing.

## Local grounding

- `README.md`
- `adr/0006-asi-evolve-closed-loop-omen-eval-and-analyzer.md`
- `adr/0012-eval-harness-analyzer-and-variant-search.md`
- `src/evals/mod.rs`
