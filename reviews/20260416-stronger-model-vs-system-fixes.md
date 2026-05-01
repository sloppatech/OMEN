# Stronger Model Vs. OMEN System Fixes
**Date:** April 16, 2026
**Current Baseline:** `qwen/qwen3.5-35b-a3b` via LM Studio, `reasoning_mode: true`, `temperature: 0.7`, `context_length: 64000`, `context_summarize: true`
**Reference Inputs:** `~/.config/omen/omen.yaml`, `reviews/20260416-omen-audit-session-analysis.md`, recent live audit/session artifacts

## Executive Summary

A stronger model would improve OMEN meaningfully, but it would not fix the most important problem exposed by the recent session trail. The current bottleneck is not only raw model capability. It is also OMEN's system behavior: premature success claims, weak distinction between hypothesis and confirmation, noisy observability, and incomplete reflection of tool failures in final user-facing responses.

The practical conclusion is:
- a stronger model should improve diagnosis quality and reduce some bad branches
- OMEN system fixes are still required to make the agent trustworthy
- the best path is not "model upgrade instead of system work"
- the best path is "system trust fixes first, then evaluate a stronger model on the cleaned system"

## Current Baseline

The current runtime configuration is not weak in an absolute sense. OMEN is already running with:
- `qwen/qwen3.5-35b-a3b`
- `reasoning_mode: true`
- `context_length: 64000`
- `context_summarize: true`
- `kv_cache_offload: true`

That means the current behavior is not representative of a tiny or obviously underpowered model. The shortcomings observed in the recent audit trail therefore cannot be attributed entirely to insufficient model size.

## Estimated Improvement From A Stronger Model Alone

These ranges are directional estimates, not benchmark claims.

| Dimension | Expected Gain From Stronger Model Alone | Classification |
|---|---:|---|
| Code understanding and bug localization | 20% to 40% | Mostly model-limited |
| Hypothesis quality and fewer wrong branches | 15% to 30% | Mostly model-limited |
| Long-context synthesis and cleaner reasoning over prior turns | 15% to 30% | Mixed |
| Tool choice and reduction in unproductive exploration | 10% to 25% | Mixed |
| Distinguishing diagnosis from confirmed fix | 10% to 20% | Mostly system-limited |
| Accurate completion claims after blocked writes or rollback | 5% to 15% | Mostly system-limited |
| Audit clarity and operator observability | 0% to 10% | Mostly system-limited |
| Error severity labeling and rollback reporting quality | 0% to 10% | Mostly system-limited |

## What A Stronger Model Should Improve

### 1. Better diagnosis quality

A stronger model should be better at:
- identifying the correct subsystem earlier
- reducing shallow or speculative root-cause explanations
- noticing contradictions between observed behavior and initial theory
- extracting the relevant implication from a code snippet with less prompting

This should reduce wasted turns during debugging and code reading.

### 2. Better long-context handling

A stronger model should be more resilient when combining:
- current prompt
- retrieved past context
- tool outputs
- prior user corrections

That matters in OMEN because session context, vector-retrieved history, and tool traces are often mixed together. A stronger model should lose less thread across that context mixture.

### 3. Better tool-use quality

A stronger model should improve:
- which tool it chooses first
- whether it reads the most relevant code region
- whether it notices a contradictory tool result sooner
- how often it needs repeated probing before converging

This should help throughput and reduce frustration, especially in debugging sessions.

## What A Stronger Model Will Not Fix Reliably

### 1. Premature "fixed" claims

The recent OMEN trail shows the main problem is not simply weak reasoning. It is that the system allows the assistant to communicate as though a task is complete before the evidence supports that claim.

A stronger model may reduce some false confidence, but it will not reliably enforce the correct state transition between:
- diagnosis
- patch attempted
- patch landed
- validation failed
- user verification pending

That requires system policy, not only a better model.

### 2. Tool-result integration failures

When a write is blocked or a validation step rolls back a patch, OMEN must surface that state cleanly in the final answer. A stronger model can help, but the reliable solution is to make completion logic and response framing depend on tool outcomes explicitly.

### 3. Audit and logging noise

Repeated `Connected: true` and `Models available: 20 models` events do not become useful just because the model is smarter. Likewise, informational `Summary updated` entries do not stop being misleading if they remain labeled as errors.

These are observability and logging design issues.

## System Fixes Required Regardless Of Model

### 1. Tighten completion semantics

OMEN should only claim resolution when:
- the edit actually landed, and
- validation passed if applicable, and
- the relevant verification step succeeded, or the response explicitly says verification is still pending

If any of those are false, the assistant should not imply completion.

### 2. Add explicit turn-status states

The agent should operate with explicit user-visible states such as:
- `diagnosis`
- `patch attempted`
- `patch landed`
- `validation failed`
- `verification pending`

This would reduce epistemic drift and make the transcript easier to trust.

### 3. Bind final responses to tool outcomes

Final user-facing messages should be constrained by actual tool results:
- blocked write means "not applied"
- rolled-back validation means "did not land"
- unresolved user-visible behavior means "not confirmed fixed"

This should be enforced by policy rather than left to model discretion.

### 4. Reduce audit verbosity

Heartbeat-style events should be throttled, deduplicated, summarized, or moved out of the main operator-facing audit stream. The current event volume makes diagnosis harder than necessary.

### 5. Clean up log severity

`error.log` should be reserved for real errors or, at minimum, severity labels should be accurate enough that a human operator can trust the channel at a glance.

## Decision Matrix

### If the goal is better raw debugging and coding throughput

Upgrade the model first. This should improve bug localization, code reading, and reduction of weak hypotheses.

### If the goal is trustworthiness and operator efficiency

Fix OMEN system behavior first. This is the faster path to reducing false closure, ambiguity, and review burden.

### If the goal is best overall quality

Do both, but sequence them:
1. tighten completion and verification policy
2. clean up audit and error surfaces
3. then evaluate a stronger model on the improved system

This ordering is important. If you upgrade the model before cleaning the system, improvements in raw reasoning will be partially hidden by the same trust and observability failures.

## Recommended Path

The recommended default is:
1. implement OMEN trust fixes first
2. preserve the current model as the baseline
3. run the same failure-prone workflows on a stronger model after system cleanup
4. compare the two systems on diagnosis quality, false-success rate, and operator clarity

That produces a cleaner answer to the real question. Instead of asking "is the stronger model better?", you get the more useful result: "how much remains model-limited after OMEN itself stops lying about completion?"

## Practical Interpretation

The rough split suggested by the recent audit trail is:
- about one third of the current pain is model quality
- about two thirds is system behavior, especially epistemic discipline and observability

That means a stronger model is worth pursuing, but it should not be treated as the primary fix for the current reliability gap.

## Conclusion

OMEN would improve with a stronger model. It would likely reason better, localize bugs faster, and waste fewer turns. But the most important current defect is not insufficient intelligence. It is insufficient discipline in how the system represents certainty, completion, and failure.

In short:
- stronger model = noticeably better
- stronger model alone = not enough
- system trust fixes first, then model upgrade evaluation = best path
