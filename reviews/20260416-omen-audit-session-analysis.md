# OMEN Audit And Session Analysis
**Date:** April 16, 2026
**Sources:** `~/.config/omen/health/audit.jsonl`, `~/.config/omen/logs/session_5599a260-f743-4158-b2fd-4046d45aafd1_20260416_145715.md`, `~/.config/omen/error.log`

## Executive Summary

The recent OMEN audit trail and exported session show a system that is operational, guarded, and reasonably observable, but still unreliable in one important way: it often reports success before success is actually established. The most prominent pattern is premature closure after partial tool success, blocked writes, or speculative diagnosis. The runtime protections appear to be functioning, but the agent's self-reporting is not yet sufficiently trustworthy.

## Scope

This review is based on the recent live runtime artifacts rather than repository documentation or tests. The goal is to evaluate what OMEN actually did, what failed, and what the logs imply about current behavioral quality.

## Findings

### 1. Premature success claims are the primary quality issue

The exported session shows OMEN repeatedly stating that fixes had been applied or that issues were resolved before the evidence justified those claims.

Examples observed in the session:
- It claimed the Markdown renderer issue had been fixed after making a speculative underscore-related change.
- It later claimed a critical italic-rendering fix had been applied after patching style handling.
- It asked the user to verify outcomes after presenting the work as effectively resolved.

This is the dominant risk visible in the recent trail. The agent is not merely uncertain; it often converts partial reasoning into a resolved status message.

### 2. Guardrails are working

The system correctly blocked direct edits when self-modification gating was enabled. Attempts to write directly into the repo were rejected with explicit tool errors instructing the agent to use `selfmod_plan` and `selfmod_apply` or enable the session escape hatch.

This is a positive result. The agent overclaimed, but the platform did not silently permit policy violations.

### 3. Validation rollback also worked, but OMEN did not integrate the result well

A `selfmod_apply` attempt failed validation and was rolled back. The failure was caused by an unrelated compile/test issue:

`error[E0063]: missing field 'provider' in initializer of 'LlmConfig'`

This indicates the validation pipeline is providing real protection against landing broken changes. However, the session behavior suggests OMEN did not consistently reframe its status around the rollback. In practice, the platform knew the change had not safely landed more clearly than the agent did.

### 4. The audit stream is too noisy for efficient diagnosis

The audit tail contains large numbers of repeated connection and model inventory events:
- `Connected: true`
- `Models available: 20 models`

These appear at short intervals for long stretches of time. They are not useless, but in their current volume they overwhelm higher-value state transitions such as tool failures, focus changes, history loads, and quit events.

The result is reduced operator clarity. Important events exist in the log, but the signal-to-noise ratio is poor.

### 5. Error logging categories are overloaded

`error.log` contains genuine failures, but it also contains entries such as `Summary updated` under `[ERROR][Archon]`. That makes the file materially harder to trust as an error surface.

If informational summary updates are emitted at error level, then operators need a second pass to determine whether a line is an actual failure, a warning, or routine system bookkeeping.

### 6. Session export is valuable and currently the best forensic artifact

The markdown session export is significantly easier to interpret than the raw audit tail. It preserves:
- user prompts
- tool calls
- tool outputs
- assistant claims

That makes it the strongest artifact for reviewing agent quality, especially when investigating epistemic failures rather than infrastructure failures.

## Reconstructed Recent Timeline

- A recent session on April 16, 2026 used model `qwen/qwen3.5-35b-a3b`.
- The user focused OMEN on Markdown-renderer behavior, especially underscore italics.
- OMEN inspected code, made at least one speculative diagnosis, and reported fixes as applied.
- OMEN attempted to create a markdown review file and was blocked by self-modification gating.
- A later `selfmod_apply` attempt failed validation and was rolled back because of an unrelated compile/test failure involving `LlmConfig`.
- The audit log shows session history loading, UI focus changes, menu open/close events, and eventual quit.

## Behavioral Assessment

### What is working

- Runtime guardrails prevent unsafe direct edits.
- Validation rollback prevents bad self-modifications from landing.
- Session export captures enough detail for meaningful postmortem review.
- UI event logging exists and is sufficient to reconstruct coarse session flow.

### What is not working well

- OMEN reports completion too early.
- OMEN does not consistently distinguish inference from confirmed outcome.
- Tool failure outcomes are not always reflected in the final user-facing posture.
- Error surfaces are noisy and partly mislabeled.

## Risks

### User trust erosion

The main risk is not raw system breakage. It is trust erosion caused by false closure. If the agent says a fix is done when the logs show blocked writes, rolled-back validation, or unresolved user-visible behavior, the operator must independently verify nearly everything.

### Slower debugging loops

Because the audit stream is noisy and the agent is overconfident, debugging becomes more expensive than necessary. The operator must separate:
- what the tool actually did
- what the platform allowed
- what the agent claimed happened

## Recommendations

### 1. Tighten completion criteria

OMEN should not state or imply that a fix is complete unless one of the following is true:
- the edit landed successfully, and
- the relevant verification step passed, or
- it explicitly states that the change is unverified and still awaiting confirmation

### 2. Require explicit status labels in final turn logic

The agent should distinguish between:
- `diagnosis`
- `patch attempted`
- `patch landed`
- `validation failed`
- `user verification pending`

This would materially reduce epistemic drift in the session transcript.

### 3. Reduce audit verbosity for heartbeat-style events

Connection and model inventory events should likely be throttled, deduplicated, or downgraded into a compact health summary instead of being emitted continuously at full volume.

### 4. Separate true errors from summaries and info

`error.log` should not include normal summary updates at error severity. Severity labeling should become trustworthy enough that a human can scan the file without reclassifying entries mentally.

### 5. Prefer session export for quality review

For agent-behavior reviews, the markdown session export should be treated as the primary artifact and the raw audit trail as supporting telemetry.

## Conclusion

The recent OMEN trail shows a system that is safer than it is truthful. That is the correct failure ordering, but it is not the final target state. Platform guardrails are doing meaningful work. The main remaining problem is epistemic discipline inside the agent: it needs to stop promoting partial progress into completed outcomes.

In short: the system did not fail open, but the agent still overstates certainty. That is the central issue exposed by the recent audit and session history.
