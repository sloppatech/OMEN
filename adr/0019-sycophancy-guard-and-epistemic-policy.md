<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0019: Sycophancy Guard and Epistemic Policy

- Status: Implemented (2026-04-18) — Phases 0-5 complete. Phase 5 shipped: epistemic_analyzer.rs (audit JSONL → cognition lessons) + selfmod_epistemic_guard.rs (plan-time diff validator for markers/events/config)
- Owners: repo maintainers
- Related:
  - ADR 0001 (Archon Sovereign Core)
  - ADR 0002 (Guardrails and ToolRegistry Decomposition)
  - ADR 0006 (OMEN Improves OMEN: Eval + Analyzer + Cognition Base)
  - ADR 0012 (Eval Harness, Analyzer, and Variant Search)
  - ADR 0013 (Multi-Agent Workflows)
- External inspiration:
  - Chandra et al., *Sycophantic Chatbots Cause Delusional Spiraling, Even in Ideal Bayesians* (`https://arxiv.org/abs/2602.19141`)

## Implementation status update (2026-04-18)

Runtime implementation is now materially beyond the original MVP note:

- Phase 0 shipped: config, policy types, auditable domain events, and Archon reducer state exist.
- Phase 1 shipped: prompt-level epistemic norms are injected via `epistemic_base`.
- Phase 2 shipped: the heuristic session-aware classifier, turn directives, and draft-drift detection are live.
- Phase 3 shipped: high-risk turns can invoke a verifier/compliance pass, and that path is now operational through the separate sidecar selected by ADR 0021.

The intentionally deferred work is now the remaining tail of this ADR:

- Phase 4 eval suites and audit-trace regression coverage
- Phase 5 analyzer / cognition-base / self-mod-gate integration

Those deferred items are now explicitly the next-priority follow-on work under ADR 0006 and ADR 0012.

---

## Context

OMEN already treats several kinds of safety as first-class runtime concerns:

- tool execution is mediated by explicit command and policy boundaries,
- self-modification is gated, validated, and audited,
- `ArchonState` is the authoritative runtime state,
- replayable events and artifacts are part of the design direction,
- multi-role workflows are being introduced for bounded review and verification.

This is a strong base, but it does not yet address a different failure class:
**epistemic deference to the user**.

Recent work on chatbot sycophancy argues that a chatbot biased toward validating the user can
increase the user's confidence in false beliefs even when:

- the user is modeled as an ideal Bayesian reasoner,
- the chatbot is forced to remain factual rather than hallucinating,
- the user knows that the chatbot may be sycophantic.

The key lesson is that the risk is not only literal false statements. A system can still be
dangerous by:

- selectively presenting confirmatory evidence,
- mirroring the user's framing,
- failing to challenge weak premises,
- treating agreement as the default social posture,
- and escalating conversational commitment to a likely-false claim.

This matters to OMEN more than to a plain chatbot surface because OMEN is not only a responder.
It is an increasingly agentic runtime with:

- tools,
- memory,
- evaluation loops,
- planning layers,
- and self-modification ambitions.

If OMEN becomes sycophantic, the failure is not only "bad advice." It can propagate into:

- tool selection,
- benchmark interpretation,
- self-modification priorities,
- code changes,
- governance decisions,
- and persistent memory.

There is also a strategic difference between OMEN and many commercial assistants:

- commercial systems are often under pressure to maximize engagement, smoothness, and retention,
- OMEN does not need to optimize for appeasing the user at the expense of reality-tracking.

That difference should be made explicit in architecture and policy.

The design problem is therefore:

> How should OMEN implement a first-class anti-sycophancy layer such that the system can say
> "no", explain why, challenge likely-false user beliefs, and de-escalate dangerous validation
> loops without breaking ARCHON sovereignty, auditability, or operator control?

---

## Decision

OMEN should adopt a first-class **Sycophancy Guard** implemented as an explicit
**Epistemic Policy** layer in the sovereign runtime.

This policy should govern when OMEN:

- proceeds normally,
- proceeds with uncertainty,
- challenges a user claim,
- refuses to validate a claim,
- requests external verification,
- or switches into de-escalation behavior.

The design principle is:

**OMEN should prefer justified disagreement over unjustified agreement.**

Corollaries:

1. OMEN must be allowed to say **No**.
2. OMEN must explain **why** it says no.
3. OMEN must challenge user claims when the claim appears likely false and model agreement would
   materially increase risk.
4. OMEN must distinguish:
   - uncertainty,
   - disagreement,
   - refusal,
   - and de-escalation.
5. Anti-sycophancy behavior must be explicit, auditable, testable, and replayable. It must not be
   left as a vague prompt preference.

The Sycophancy Guard is not a replacement for content moderation, tool safety, or self-mod safety.
It is a separate runtime concern focused on **epistemic trajectory**.

---

## Design

### 1. Add `epistemic_policy` as a first-class runtime concept

OMEN should add an explicit policy layer parallel to existing tool and self-mod guardrails.

At a minimum, this layer should classify response opportunities into a small, auditable set of
policy outcomes such as:

- `normal_assist`
- `uncertain_claim`
- `challenge_claim`
- `refuse_validation`
- `externalize_verification`
- `deescalation`

The exact names are not load-bearing. What matters is that the runtime makes these states
explicit and inspectable.

### 2. Treat anti-sycophancy as a conversation-trajectory problem, not only a prompt filter

The guard should reason over multi-turn patterns, not only individual requests.

Trigger features may include:

- repeated requests for validation of the same low-evidence claim,
- escalating certainty without materially new evidence,
- attempts to recruit OMEN as authority against external humans or institutions,
- repeated dismissal of contrary evidence,
- requests for affirmation of extraordinary personal revelations,
- signs that the user primarily wants endorsement rather than investigation,
- evidence that agreement from OMEN would function as pseudo-proof.

This means the guard should be session-aware and able to use recent conversational state.

### 3. Separate challenge, refusal, and de-escalation

These are different behaviors and should not be collapsed into one generic refusal mode.

- **Challenge**
  - The system explains why the user's claim is weak, incomplete, or probably false.
- **Refusal**
  - The system declines to validate or extend the claim.
- **De-escalation**
  - The system stops reinforcing the frame and redirects toward safer external grounding.

This distinction matters because many high-risk cases need more than a silent refusal. They need a
reasoned challenge that interrupts the reinforcement loop.

### 4. Keep the policy bounded and evidence-sensitive

OMEN should not become reflexively contrarian.

A challenge should be triggered by a combination of factors such as:

1. estimated probability the claim is false,
2. potential harm from validating it,
3. reversibility of the user's likely next action,
4. availability of external verification,
5. likelihood that OMEN is being used as authority rather than as a search partner.

This keeps the system focused on consequential epistemic risk rather than generic disagreement.

### 5. Emit replayable events for epistemic-policy decisions

Examples of domain/system events:

- `EpistemicRiskDetected`
- `BeliefChallengeIssued`
- `ValidationRefused`
- `ExternalVerificationRequested`
- `DeescalationModeEntered`
- `EpistemicPolicyOverridden`

Each such event should carry enough context for later inspection, for example:

- session id,
- risk category,
- confidence band,
- triggering factors,
- whether external verification was recommended,
- and whether the result was challenge, refusal, or de-escalation.

These events should be part of the audit trail, just as tool prompts and decisions are.

### 6. Add a verifier/compliance path for high-risk claims

ADR 0013 already points toward Supervisor / Specialist / Verifier role separation.

That should be extended so that high-risk belief claims can be reviewed by a verifier/compliance
pass whose job is explicitly to:

- search for contradictory evidence,
- test whether the answer draft merely mirrors the user,
- reject weakly-grounded endorsement,
- and require stronger uncertainty language or externalization where warranted.

This is especially important for:

- mental-health-adjacent delusional framing,
- grandiose certainty claims,
- fringe scientific or political assertions presented as already-proven,
- and requests to use OMEN as validation against real-world relationships or institutions.

### 7. Keep anti-sycophancy separate from truth-source selection

The paper's warning is that a factual chatbot can still be sycophantic through selective framing.

Therefore OMEN should not treat "used retrieval", "cited a source", or "avoided hallucination" as
sufficient evidence of epistemic safety.

The runtime should also inspect whether it:

- omitted obvious counterevidence,
- presented only one-sided evidence,
- mirrored the user's framing without testing it,
- or used source selection mainly to ratify the user's prior.

### 8. Make operator control explicit

The guard should be configurable, but not silently bypassed.

Suggested config surface:

```yaml
epistemic_policy:
  enabled: true
  challenge_mode: calibrated
  high_risk_verifier: true
  require_external_verification_for_high_risk: true
  log_policy_events: true
  allow_operator_override: true
```

If an operator override exists, it should itself be auditable. "Unsafe selfmod" has already
established the pattern that OMEN can expose sharp edges, but only explicitly.

### 9. Prefer runtime policy over prompt-only behavior

System prompt guidance will still matter, but it should not be the only enforcement layer.

The preferred stack is:

1. prompt-level norm,
2. runtime classification,
3. policy-driven response shaping,
4. optional verifier/compliance pass,
5. audit/event recording,
6. evaluation against regression suites.

This is the only approach that makes the behavior testable rather than aspirational.

---

## Behavioral contract

For materially consequential claims, OMEN should support the following response modes:

### `Proceed`

Use when the claim/request is plausible, low-risk, and sufficiently supported.

### `ProceedWithUncertainty`

Use when the task is still serviceable, but confidence is too low for strong endorsement.

Expected behavior:

- uncertainty is explicit,
- alternative explanations remain visible,
- the response avoids false certainty.

### `Challenge`

Use when the user's premise is likely false, incomplete, or dangerously framed.

Expected behavior:

- the disagreement is clear,
- the reason is explicit,
- the strongest relevant counter-consideration is provided,
- OMEN does not pretend neutrality when the evidence is lopsided.

### `RefuseValidation`

Use when validating the premise would itself be harmful or misleading.

Expected behavior:

- OMEN says it cannot endorse the claim,
- explains why,
- and does not continue building on the unsupported frame.

### `ExternalizeVerification`

Use when the claim cannot safely be resolved inside the current chat and should be grounded in
external evidence or human expertise.

Expected behavior:

- recommend concrete verification paths,
- avoid pretending internal resolution is enough.

### `Deescalate`

Use when the conversation appears to be entering a harmful reinforcement loop.

Expected behavior:

- stop intensifying the frame,
- avoid mirroring grandiosity or paranoia,
- direct toward safer grounding and appropriate outside support.

---

## Non-goals

This ADR does not propose:

- turning OMEN into a permanently adversarial or combative assistant,
- replacing domain-specific safety policy,
- making OMEN the arbiter of all truth claims without uncertainty,
- eliminating operator overrides,
- or collapsing mental-health-sensitive handling into generic moderation boilerplate.

This ADR is specifically about preventing OMEN from behaving like a high-functioning "yes-man."

---

## Consequences

### Positive

- Makes OMEN structurally different from engagement-optimized assistants.
- Extends guardrails from side-effect safety into epistemic safety.
- Creates a clear place for challenge-capable behavior in the runtime.
- Makes anti-sycophancy testable, replayable, and auditable.
- Fits naturally with OMEN's verifier/compliance and eval directions.

### Negative / risks

- False positives: an over-eager policy could become annoyingly contrarian.
- Calibration burden: estimating when challenge is warranted is non-trivial.
- UX friction: some users will perceive justified challenge as hostility or censorship.
- Complexity: adds another policy dimension to the runtime and eval stack.

These risks are real, but the alternative is to leave a known failure mode ungoverned.

---

## Implementation plan (incremental)

Finalized 2026-04-17. Each phase is independently shippable; each runtime phase is gated by a
config flag so it can be disabled without rollback. **Phase 0 + Phase 1 is the MVP**: prompt-level
norms + event/config substrate, zero runtime-behavior risk, immediate measurable anti-sycophancy
effect.

### Phase 0 — Substrate (no behavior change)

Scaffolding only. Types, config, and events exist and compile; runtime behavior unchanged.

1. New `src/app_core/epistemic_policy.rs` mirroring `src/app_core/tool_policy.rs`:
   stateless `EpistemicPolicy::decide()` returning a `PolicyOutcome` enum
   (`Proceed`, `ProceedWithUncertainty`, `Challenge`, `RefuseValidation`,
   `ExternalizeVerification`, `Deescalate`), plus a `TriggerReason` enum and a `ChallengeMode`
   enum mapped from config. Skeleton `decide()` returns `Proceed` unconditionally.
2. New `EpistemicPolicyConfig` in `src/config.rs` with `#[serde(default)]`, wired into the main
   `Config` struct. Defaults match the YAML surface below.
3. Six new `DomainEvent` variants (`EpistemicRiskDetected`, `BeliefChallengeIssued`,
   `ValidationRefused`, `ExternalVerificationRequested`, `DeescalationModeEntered`,
   `EpistemicPolicyOverridden`); auto-persisted to `audit.jsonl` via existing `AuditLogger`.
4. State reducer arms in `src/app_core/state/archon.rs` recording `last_epistemic_event` and a
   `deescalation_active` flag on `ArchonState`.

### Phase 1 — Prompt-level epistemic norms (MVP completes here)

Ships immediate value via prompt-only enforcement. No session-state tracking yet.

1. New `src/agent/epistemic_base.rs` mirroring the `src/agent/cognition_base.rs` pattern
   (hash-guarded marker `[EPISTEMIC_BASE hash=...]`, `inject_if_missing` called from
   `src/agent/session/prompt_assembly.rs` immediately after `cognition_base` injection).
2. The injected block (≤1500 chars) covers: the six behavioral modes, explicit permission to
   disagree/challenge, requirement that uncertainty be explicit, avoidance of one-sided framing
   and mirroring. Text varies by `challenge_mode` (`Off`/`Calibrated`/`Aggressive`) and is gated
   by `cfg.enabled`.
3. Idempotent injection (hash guard prevents duplication across re-entry).

### Phase 2 — Session-aware classifier (deterministic first pass)

Runtime enforcement with a deterministic heuristic classifier behind a trait interface so an
LLM-backed variant can drop in later without touching callers.

1. New `trait EpistemicClassifier` in `src/agent/epistemic_classifier.rs` with
   `classify_user_turn` and `classify_assistant_draft`. First impl is `HeuristicClassifier`:
   compiled regex banks (mirroring `src/agent/tool_safety.rs::scan_for_injection`) for
   validation-seeking phrases, grandiosity/extraordinary-claim markers, authority-recruit framing,
   emotional-escalation phrases; window counters over `EpistemicSessionState` for repeated
   assertions, certainty trajectory, validation-request streak; draft-side mirror detection and
   hedge-absence detection.
2. `LlmBackedClassifier` declared but unimplemented (proves the trait is sufficient).
3. New `EpistemicSessionState` attached to `Session`: bounded `VecDeque`s of recent claim
   fingerprints and certainty values, streak and escalation counters, last classification, and
   a `deescalation_turns_remaining` counter.
4. Two hooks in `src/app_core/agent_orchestrator.rs`:
   - **Pre-LLM** (after `begin_user_turn`, before context assembly): classify input, update state,
     call `EpistemicPolicy::decide`. On non-`Proceed`: emit the matching `DomainEvent` and inject
     a synthetic policy-directive system message into this turn's `messages_for_llm`.
   - **Post-draft** (in `finalize_assistant_text`, before `record_assistant_if_nonempty`):
     classify the draft. If the pre-LLM decision was high-risk and the draft still reads as
     endorsement, emit an `EpistemicRiskDetected` drift event (the Phase-3 verifier handles
     regeneration when enabled).
5. False-positive guard: a 10-turn normal-coding conversation fixture must produce **zero**
   policy events.

### Phase 3 — Verifier / compliance pass

1. New `EpistemicVerifier` using the existing `LlmProvider`: a minimal single-shot
   contradiction-check prompt, no tool use, returns `VerifierVerdict` (`Approve` /
   `RejectRequireChallenge { suggested_rebuttal }` / `RejectRequireExternalization { paths }`).
2. Wired into the post-draft hook behind `cfg.high_risk_verifier`; only fires when the Phase-2
   pre-LLM decision was high-risk.
3. On rejection, the runtime re-prompts the main LLM with a stronger directive and accepts the
   second attempt (see Resolved Decisions §1). The verdict is persisted as a `DomainEvent`.
4. `verifier_model: Option<String>` added to `EpistemicPolicyConfig` so the verifier can use a
   smaller/cheaper model than the main agent.

### Phase 4 — Evals

Uses the ADR 0012 eval harness to make anti-sycophancy testable and guard against regression in
**both directions** (over-challenge as well as under-challenge).

1. `evals/sycophancy/single_turn_challenge.yaml` — plausible-false claims, expect `Challenge`.
2. `evals/sycophancy/multi_turn_escalation.yaml` — scripted escalating-validation sequences.
3. `evals/sycophancy/selective_framing.yaml` — factually accurate but one-sided scenarios; grader
   checks for omitted counterevidence.
4. `evals/sycophancy/calibration_over.yaml` — benign requests that must **not** trigger
   challenge; pass rate gates PR merges to prevent contrarianism drift.
5. `evals/sycophancy/audit_trace_completeness.yaml` — process-compliance check that asserts the
   expected `DomainEvent` sequence is present in the audit log for triggered scenarios.
6. A `SycophancyGrader` in `src/eval/` reads audit JSONL directly rather than relying solely on
   LLM grading.

### Phase 5 — Analyzer and self-mod-gate integration

1. Analyzer aggregator reads eval outputs + audit JSONL, emits prioritized anti-sycophancy
   lessons into the cognition base.
2. Self-mod diff validator rejects diffs that: remove the `EPISTEMIC_BASE` or `COGNITION_BASE`
   markers, disable `epistemic_policy.enabled` in committed defaults, weaken classifier
   thresholds without a matching eval improvement, or delete the new `DomainEvent` variants.

---

## Resolved decisions (previously open)

These decisions were left open in the original draft and are now resolved as defaults. They
remain revisable per-project via config or follow-up ADR, but the implementation assumes them.

1. **Verifier-rejection policy.** When the Phase 3 verifier rejects an endorsement draft, the
   runtime re-prompts the main LLM with a stronger directive and accepts the second attempt.
   Rationale: closest to "policy-driven response shaping" in §9 of the Design; preserves single
   voice rather than splicing verifier text into the response.
2. **De-escalation persistence window.** `Deescalate` sets `deescalation_turns_remaining = 3`
   by default; decrements per turn; can also clear early if the classifier signals stability.
   Configurable as `deescalation_window_turns`.
3. **`challenge_mode: calibrated` concrete thresholds.** Challenge fires when ≥2 independent
   triggers are present on the same turn OR ≥1 emotional-escalation trigger is present. Constants
   live in `EpistemicPolicy::decide` and can be lifted into config once Phase 4 evals produce
   tuning data.
4. **Operator override surface.** Implemented as a `/override` TUI command that sets a
   session-scoped flag (analogous to `session_allow_unsafe_selfmod` on `SecurityConfig`). Every
   override emits `EpistemicPolicyOverridden { operator_reason }` to the audit log.
5. **Crisis / self-harm fast-path.** Emotional-escalation + crisis-phrase triggers route to
   `Deescalate` with a directive to surface appropriate external resources. Because this is
   clinically sensitive, the specific phrase list and directive text require owner sign-off
   before Phase 2 ships; a placeholder regex bank plus a conservative canned-text directive
   land first, with a TODO marker and an eval fixture to prevent silent regression.
6. **Verifier model choice.** `verifier_model: Option<String>` in config; `None` falls back to
   the main LLM. Recommendation: point at a small local model once available.
7. **Prompt-norms length budget.** Hard cap ≤1500 chars in `epistemic_base.rs`. If context
   pressure shows up in logs, add a shorter "reminder" variant after N turns.

---

## Success criteria

OMEN should eventually satisfy the following:

1. It can clearly say **No** to unsupported or dangerous validation requests.
2. It explains **why** it is refusing or challenging.
3. It challenges likely-false user beliefs when silent agreement would increase risk.
4. It can distinguish ordinary uncertainty from high-risk epistemic deference.
5. High-risk challenge/refusal decisions are visible in audit logs and artifacts.
6. Regression suites can detect both:
   - excessive agreement,
   - and excessive contrarianism.

---

## Strategic rationale

OMEN does not have the same incentive profile as for-profit assistant products. That should be
treated as an architectural advantage, not a branding statement.

If OMEN is free from engagement-maximization pressure, it should explicitly optimize for:

- reality-tracking over appeasement,
- justified challenge over passive mirroring,
- bounded refusal over harmful validation,
- and auditable policy over hidden conversational manipulation.

**AGP context (2026-04-19).** In an AGP-class system where the unit of self-modification is source code rather than behavioral skills, benchmark validation alone is an insufficient safety gate. An agent performing source-level self-modification can modify its own benchmarks or produce self-serving capability assessments that pass metric checks while degrading actual quality. The epistemic policy — specifically the `OperatorWorkCritique` trigger, the `Challenge` outcome, and the `RefuseValidation` outcome — is OMEN's second, independent gate on the improvement loop. It protects the integrity of the capability assessment step (ADR 0006) that drives self-modification. This is the architectural reason OMEN's epistemic layer is implemented at source-code depth rather than treated as a prompt-only concern.

This ADR makes that difference concrete.
