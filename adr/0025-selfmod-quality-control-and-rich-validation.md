# ADR 0025: Selfmod Quality Control and Rich Validation

- Status: Accepted (2026-04-19)
- Owners: repo maintainers
- Related:
  - ADR 0005 (Phase 5 Self-Modification Surgicality — selfmod loop)
  - ADR 0010 (Search-Replace Selfmod Interface)
  - ADR 0012 (Eval Harness + Analyzer + Variant Search)
  - ADR 0016 (Greenfield Project Creation)
  - ADR 0024 (Selfmod Tool-Workflow Guidance)
  - `reviews/20260419-greenfield-session-export-review.md`

---

## Context

The Apr-19 greenfield selfmod session showed that the core selfmod safety loop works:
failed patches were rolled back, and repeated compiler errors did not leave broken
intermediate states in the repository.

However, the same session also showed that the loop is currently a compile-gated patch
queue rather than a full engineering quality-control system. The final patch compiled, but
was unsafe to call:

- Git and Go commands were built without reliably setting the generated project directory
  as the command working directory.
- The `Brief` argument was ignored while a hardcoded `new_project` path was used.
- The feature was only exposed as a Rust module, not as an agent-callable tool.
- `git diff --check` still failed.
- Runtime `error.log` churn remained in the working tree.
- The model declared "Task complete" after compilation, despite incomplete and unsafe
  behavior.

This reveals the next selfmod maturity gap: rollback protects repository integrity, but it
does not prove that a change satisfies the user's intent or preserves semantic safety.

---

## Decisions

### 1. Separate validation from acceptance

`selfmod_apply` validation must distinguish:

1. **Build validation** — code compiles and tests pass.
2. **Patch hygiene** — diff is clean, scoped, and free of unrelated tracked churn.
3. **Semantic acceptance** — the change satisfies task-specific safety and integration
   criteria.

A patch may be build-valid but acceptance-invalid. OMEN must not summarize such a patch as
complete.

### 2. Add default quality gates to every selfmod apply

Every `selfmod_apply` run must include these baseline gates unless explicitly disabled by a
repo-maintainer override:

- `git diff --check` over touched files.
- Reject tracked runtime-log churn (`error.log`, audit tail snapshots, generated health
  logs) unless the plan intent explicitly targets those files.
- Surface compiler warnings for touched files as validation warnings; warnings that indicate
  ignored inputs (`unused variable`, `dead_code` for new public APIs) must be treated as
  acceptance failures for selfmod-created code.
- Verify that the final touched-file set matches the plan's declared impact set.

These gates are not replacements for `cargo test`; they are minimum hygiene checks around
it.

### 3. Add task-specific semantic gates

`selfmod_plan` must declare an acceptance profile, either explicitly or inferred from the
changed files and intent. `selfmod_apply` then runs the corresponding semantic checks.

Initial profiles:

- **Tool integration**: if the intent says a tool was added or made callable, verify that it
  appears in `ToolRegistry` schemas and has an executable dispatch path.
- **Side-effectful command code**: if touched Rust code constructs `std::process::Command`
  or manipulates Git/project scaffolds, verify commands are scoped with `current_dir`,
  `git -C`, or an equivalent explicit path discipline. This gate must fail on unscoped
  `git add`, `git commit`, package-manager init, or project-init commands.
- **Greenfield scaffold**: verify project names come from validated brief data, the provided
  brief is serialized into the generated project, and generated-project operations do not
  run in OMEN's repository root.
- **Public API argument use**: for new public functions, verify non-placeholder arguments are
  used or intentionally prefixed with `_` and documented as deferred.

The profile list is expected to grow as selfmod covers more domains.

### 4. Require structured acceptance evidence

`selfmod_apply` must return structured validation output, not only a free-form text block.
At minimum:

```yaml
build:
  passed: true
  command: cargo test
hygiene:
  passed: true
  checks: [...]
semantic:
  passed: false
  profile: side_effectful_command_code
  failures:
    - file: src/agent/tools/greenfield/scaffold.rs
      reason: git commit command has no current_dir or git -C scoping
acceptance:
  status: rejected
```

The agent may only claim completion when `acceptance.status == accepted`.

### 5. Add validation-failure loop control

After repeated failed `selfmod_apply` attempts on the same file or same diagnostic class,
the agent must stop patching and produce a concise failure analysis instead of continuing
trial-and-error edits.

Default rule:

- after 3 failed apply attempts with substantially similar diagnostics, stop;
- summarize the failing diagnostic class;
- propose the next patch at design level;
- wait for a new user turn or a higher-capability verifier pass before continuing.

This prevents compiler-error ping-pong from turning into low-quality local search.

### 6. Make completion claims audit-backed

When an autonomous selfmod run completes, the final assistant summary must cite the actual
accepted plan id and accepted validation profile. If validation passed but semantic
acceptance failed, the summary must say "compiled but not accepted" and list the remaining
acceptance failures.

---

## Non-Goals

- Replacing human review. Rich validation reduces obvious failures; it does not make
  autonomous edits mergeable by default.
- Proving arbitrary semantic correctness. The goal is targeted, high-signal acceptance
  checks for known failure classes.
- Blocking all warnings globally. Warning escalation applies to touched/selfmod-created code
  and warning classes that imply incomplete implementation.
- Making greenfield project creation complete in this ADR. ADR 0016 remains the feature
  specification; this ADR defines the selfmod quality gates needed before such work can be
  trusted.

---

## Success Criteria

- A compile-green patch that leaves `git diff --check` failures is rejected or marked
  acceptance-invalid.
- A patch that adds tracked runtime-log churn outside its declared intent is rejected.
- A scaffold patch with unscoped Git or package-manager commands is rejected even if
  `cargo test` passes.
- A patch that claims to add an agent-callable tool but does not register it in the tool
  registry is rejected by the tool-integration profile.
- The agent's final selfmod summary differentiates "compiled", "validated", and "accepted".
- Repeated equivalent validation failures stop after the retry budget and produce a failure
  analysis instead of another patch attempt.

---

## Implementation Notes (rolling)

- 2026-04-19: ADR created after review of
  `/home/omen/.config/omen/logs/session_7d0eb0d8-e4cd-476a-84da-8f32b0ee8e8a_20260419_235033.md`.
  The session demonstrated that rollback/compile validation protected the repo, but
  semantic quality gates were missing.
