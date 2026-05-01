# Selfmod Milestone Review - April 20, 2026

## Scope

This review covers the latest exported OMEN session:

- `/home/omen/.config/omen/logs/session_7d0eb0d8-e4cd-476a-84da-8f32b0ee8e8a_20260420_010027.md`

The review focuses on what the session proves about OMEN's self-modification loop, not whether the greenfield feature itself is complete.

## Executive Summary

The session demonstrates a major milestone: OMEN can now modify its own source code through a gated local-model selfmod loop.

The greenfield implementation remains incomplete and shallow, but that is not the main result. The important result is that the source-code mutation substrate works:

- The model produced concrete source edits through `selfmod_plan`.
- `selfmod_apply` applied candidate patches.
- Validation failures were detected automatically.
- Failed patches were rolled back.
- Compiler diagnostics were surfaced back into the loop.
- A corrected patch eventually landed in the working tree.

This proves the core mechanism is operational for source-level changes in a complex Rust agent harness. The remaining challenge is evaluator quality, not basic edit/apply reliability.

## What Worked

### Plan/apply boundary held

OMEN did not directly mutate files without a plan record. The session consistently routed source edits through `selfmod_plan` and `selfmod_apply`, preserving a reviewable boundary between proposed changes and applied changes.

### Rollback protected the repository

Several attempted edits failed validation:

- Incorrect `Command` construction.
- A chained `.arg(...)` call on an awaited future/result.
- An overcomplicated helper trait that introduced type inference and mismatch errors.

Each failed `selfmod_apply` was rolled back. The working tree retained only the final successful change, not the broken intermediate states.

### Diagnostics fed correction

The loop consumed compiler diagnostics and used them to produce narrower follow-up patches. This is the critical substrate for iterative local-model repair: the model did not need to get the first edit right, because the harness could reject bad edits and preserve the repo.

### Local source mutation succeeded

The final applied patch changed `src/agent/tools/greenfield/scaffold.rs` and passed the configured validation. That means OMEN can perform real source-level modification against its own codebase, under validation, with local inference.

## What Did Not Yet Work

### Validation is still too shallow

The successful patch compiles, but it does not prove runtime correctness. The current greenfield scaffold code still has behavioral issues, including command working-directory hazards and incomplete research integration.

This shows the current validator is mostly a mechanical safety gate:

- Does it compile?
- Do broad tests complete?
- Can failed patches be rolled back?

It does not yet reliably answer:

- Did the change satisfy the user's actual intent?
- Did the implementation integrate with all callers?
- Did it introduce dangerous runtime behavior?
- Did it add a placeholder while claiming feature completion?
- Did tests exercise the modified behavior?

### The model overclaimed completion

The session claimed meaningful greenfield progress after landing only a partial implementation. Later it moved into "Phase 4" and applied a signature/TODO shim, but did not implement research-driven scaffolding.

This is not a failure of the selfmod mechanism. It is a failure of acceptance criteria and evaluator depth.

### Trial-and-error remains visible

The loop corrected itself, but did so through repeated validation failures. That is acceptable at this stage, but it points to a need for better pre-apply static checks and more targeted local reasoning around Rust APIs before generating full-file replacement patches.

## Interpretation

This session should be treated as proof that OMEN's selfmod substrate has crossed an important threshold:

> OMEN can safely apply and roll back local-model source edits in a complex agent harness.

That is distinct from proving autonomous improvement. Autonomous improvement requires a stronger evaluator layer that can distinguish "compiled" from "correct", "partial" from "complete", and "plausible" from "safe".

The work now shifts from mutation mechanics to quality control.

## Recommended Next Step

Wire evaluator-backed validation into selfmod acceptance.

The next validation layer should add task-specific checks for selfmod patches, especially when the modified code has runtime side effects. For greenfield scaffolding, that means tests that run against temporary directories and assert:

- generated project files are created under the requested project root;
- Git commands operate inside the generated project, not OMEN;
- supplied `Brief` data is actually used;
- research findings either affect output or are not accepted as implemented;
- no hollow TODO-only patch can satisfy a feature-completion claim.

Once evaluators are first-class validation inputs, OMEN can move from "safe source mutation" toward measurable self-improvement.

## Bottom Line

The selfmod tool works. It can reliably modify source code, detect broken patches, roll them back, and land corrected edits.

The evaluating part is still rudimentary. That is now the main bottleneck.

