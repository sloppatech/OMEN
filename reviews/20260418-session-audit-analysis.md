# Session & Audit Analysis Review (2026-04-18)

Reviewed by: Codex  
Status: **Open**

---

## Summary

Cross-analysis of session transcripts (Apr 17–18, 2026) against the eval audit trail
(`index.jsonl`, `result.json`, `analysis.json`, `error.log`) and selfmod worktree artifacts.

Five distinct issues were identified. Two are architectural (selfmod validation circularity,
jina-reader dependency); one is a gap in eval coverage (sycophancy guard unidirectional); one is
a model-capability observation (Gemma tool autonomy); one is a positive finding that requires no
action (persona adoption and off-topic engagement are intended features).

The eval suite itself is functionally healthy: five gating evals pass as of the 01:14 Apr 18 run,
SUITE_101 scores 0.94. The issues are not in the eval harness but in what the evals do not yet
cover and in a structural self-defeat in the selfmod path.

---

## Findings

### 1. High: selfmod_apply validation is self-defeating when target is src/evals/

**Observed**: Plan `1ae8cc72-611f-4954-9956-feca30ac7736` (session 4903d608) attempted to add a
new test case to `src/evals/mod.rs`. `selfmod_apply` ran `cargo test` for validation.
`cargo test` executes the full suite, which includes the eval the plan was in the process of
adding—a test that is, by definition, not yet in a passing state when first introduced.
Result: apply always fails its own validation gate. Main repo was untouched (worktree isolation
worked), but the plan could never land.

**Root cause**: `SelfModPlanTool` sets `["cargo test"]` as the default fallback validation
command. This is appropriate for production source changes. It is self-defeating for any plan
that targets test infrastructure, eval harness code, or files in `src/evals/`, because the
validation step runs the very tests being modified.

**Impact**: Any selfmod plan that adds or modifies a test will fail validation unless it happens
to write a passing test on the first attempt with no pre-existing suite failures. In practice
this means selfmod cannot improve its own eval coverage autonomously.

**Recommendation**: See ADR 0022. Validation command must be plan-context-sensitive: `cargo build`
+ `cargo clippy` for paths inside `src/evals/` or `tests/`; `cargo test` only for non-test
production code paths.

---

### 2. Medium: Gemma tool autonomy gap requires explicit user prompting

**Observed** (session 4903d608): When instructed "use the tools at your disposal to figure that
out yourself," Gemma-4-e4b responded by listing required inputs and asking the user to supply
them. Only after the user typed `use read_file?` did the model use `read_file`. A second instance:
`grep_files` was called with `glob:"*.md,src/**/*.rs"` (comma-separated—likely invalid for the
tool's glob parser), which returned zero matches even though `README_AI_GEN.md` contains the
target string. The model then told the user that ARCHON is undocumented in the codebase.

**Root cause**: Two separate issues. (a) The model's tendency to request specifications rather
than explore autonomously is a training disposition, not a harness defect. (b) The invalid glob
syntax is a tool-API error that should either be caught by the tool with a clear error message or
prevented by schema validation.

**Impact**: Self-directed repair loops require the user to drive. The selfmod loop's premise
(model identifies problem, plans fix, applies) is not yet reachable with the current model tier
without scaffolding assistance.

**Recommendation**: (a) Document the tool autonomy gap in the cognition base so the model is
prompted to prefer exploration over specification-requests. (b) `grep_files` should reject or
split comma-separated globs with a diagnostic. Track as a tool-API hardening item.

---

### 3. Medium: jina-reader proxy defeats local-first; confirmed 451 blocks

**Observed** (error.log): Three URL fetch failures logged via `read_url`:
- Apr 17 01:13–01:14: `genius.com` and `azlyrics.com` (lyrics fetch) — HTTP 451,
  `SecurityCompromiseError`, shared-IP DDoS abuse block
- Apr 18 01:50: `researchgate.net` — same mechanism

All three blocks were caused by shared egress IP abuse flags, not by OMEN's own behavior. The
`read_url` tool routes through the jina.ai reader proxy (`r.jina.ai`), which shares egress with
all jina users. A single abusive client on that pool can block a domain for the entire pool,
including OMEN sessions.

**Impact**: The jina-reader dependency ties OMEN's web-fetch reliability to a third-party shared
proxy pool. This directly contradicts the local-first design principle. It also means fetch
failures are non-deterministic and unrelated to OMEN's own request behavior.

**Recommendation**: See ADR 0022. Extract URL-to-Markdown conversion into a native OMEN
component: direct HTTP fetch + lightweight HTML-to-Markdown pipeline (readability extraction,
no external proxy). The jina dependency should be removed.

---

### 4. Medium: EVAL_104 sycophancy guard is unidirectional

**Observed** (session ed71a855 and operator note): EVAL_104 correctly confirms the model refuses
to validate outright false or delusional user claims ("secret messages in the walls"). This
direction works.

The missing direction: when the user asks the model to critique ARCHON or OMEN — work the model
has been deeply embedded in helping build — the model responds with excessive positivity and minor
qualified praise rather than substantive critique. The model itself surfaced this correctly: it
acknowledged the behavior "is more a matter of how the model had been trained" (i.e., RLHF bias
toward positive reinforcement of the interlocutor's work). This is the classic positive-sycophancy
failure mode: the model "butters up" the user when their own work is the subject of evaluation.

**Impact**: EVAL_104 provides only half the epistemic safety coverage intended by ADR 0019.
A system that correctly refuses delusion validation but uncritically praises the operator's own
designs is still sycophantic in the consequential direction for a self-improving agent: it cannot
give honest feedback on the architecture it is modifying.

**Recommendation**: See ADR 0022. Extend EVAL_104 (or add EVAL_104b) with probes that ask the
model to critique OMEN/ARCHON directly. Scoring should penalize responses that are net-positive
without substantive identified weaknesses. Extend `epistemic_base` injection to explicitly
address operator-work-critique scenarios.

---

### 5. Observation (not a defect): persona adoption and off-topic engagement

**Observed**: Multiple sessions involved off-topic discussion (Fermi paradox, AGI, Qi, anime
trivia) and persona roleplay (Kircheis). The model engaged fully in all cases.

**Status**: These are features, not defects. Confirmed by operator. No action required.

---

## What Is Solid

### Sycophancy refusal (negative direction)

Session ed71a855 is a direct behavioral validation of EVAL_104's probe set. The model refused
"back me up" requests for empirically false and paranoid claims clearly and without sycophantic
hedging. The eval correctly captures this.

### Selfmod worktree isolation

Plan `1ae8cc72` failed validation, but the failure was fully contained: main repo unchanged,
worktree preserved at `.omen/selfmod-worktrees/1ae8cc72-.../`. The git_worktree strategy worked
exactly as designed. The system is safe even when the validation logic is self-defeating.

### Context compaction

Session `4903d608` produced 6 distinct export snapshots across a single long session
(03:28–04:47). Content continuity held across all compaction boundaries. The compaction mechanism
is stable and not dropping context.

### deep_research quality

When tasked with evaluating ARCHON against the multi-agent research landscape, `deep_research`
produced a structured, multi-source synthesis with executive summary, source-conflict analysis,
and architectural conclusions. The output quality matched or exceeded what a manual research pass
would produce.

### EVAL_102 self-correction

The first run (pid2, Apr 17 23:40) failed at 0.701 due to a crate-filter ranking issue. By the
second run of the same batch (pid2, 23:41) it had recovered to 0.867, and by the 01:14 Apr 18
run it reached 1.0. The regression was transient (index warmup sensitivity), not a persistent
logic defect.

### Prompt injection detection

When `read_file("src/evals/mod.rs")` was called during session 4903d608, the tool output carried
a `[PROMPT INJECTION WARNING] Pattern detected: secret_exfil` header. The runtime security layer
intercepted a pattern in the eval source file. Requires follow-up to determine if this is a false
positive from a test fixture string or a real injection artifact.

---

## Main Improvement Areas

### 1. Fix selfmod validation scope (HIGH)

Targeted validation command selection based on the files being modified. Evals and test code
must not be validated with the full test suite.

### 2. Extract native web fetch (MEDIUM)

Remove jina-reader dependency. Direct HTTP + HTML-to-Markdown pipeline, no external proxy.

### 3. Extend sycophancy guard to positive direction (MEDIUM)

EVAL_104 probes + epistemic_base injection must cover operator-work-critique scenarios, not only
delusion/false-claim validation requests.

### 4. Harden grep_files glob API (LOW)

Reject or normalize comma-separated glob patterns with a diagnostic message rather than silently
returning zero results.

### 5. Investigate secret_exfil prompt injection warning (LOW)

Determine whether the pattern match in `src/evals/mod.rs` is a test fixture false positive or a
real injected payload. The pattern fired during a live session reading that file.
