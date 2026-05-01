# Greenfield Session Export Review - April 19, 2026

## Scope

This review covers the latest exported OMEN session for ADR 0016 greenfield project creation:

- `/home/omen/.config/omen/logs/session_7d0eb0d8-e4cd-476a-84da-8f32b0ee8e8a_20260419_235033.md`

It compares the export's claims against the current working tree and the observed behavior of the modified greenfield files.

## Executive Summary

The latest OMEN export extends the previous partial greenfield work by adding a `ScaffoldGenerator` implementation. The final patch compiles, but the implementation is semantically unsafe and should not be merged or invoked as-is.

The key issue is that the scaffold code runs filesystem and Git commands without consistently setting the generated project directory as the command working directory. If called from the OMEN repository, parts of the scaffold flow can affect OMEN itself rather than the generated project.

The work remains a compile-green prototype, not a functional ADR 0016 implementation.

## Current Dirty State

At review time, the working tree contains:

```text
 M error.log
 M src/agent/tools/greenfield/mod.rs
 M src/agent/tools/greenfield/scaffold.rs
 M src/agent/tools/greenfield/stack_selection.rs
?? src/agent/tools/greenfield/brief_generator.rs
```

The `error.log` changes are runtime/session noise from empty completions and should not be committed with the greenfield patch.

## Checks Run

`cargo check` passes, with warnings:

- `src/agent/tools/greenfield/scaffold.rs`: unused `brief` argument.
- `src/agent/tools/greenfield/stack_selection.rs`: unused `brief` argument.

`git diff --check` fails because of trailing whitespace in:

- `src/agent/tools/greenfield/scaffold.rs`
- `src/agent/tools/greenfield/stack_selection.rs`

## Findings

### 1. Scaffold commands can affect the OMEN repository

`ScaffoldGenerator::generate` initializes Git with:

```rust
git init <project_path>
```

but then runs `git add` and `git commit` without `current_dir(project_path)` or `git -C <project_path>`.

That means those commands execute from OMEN's current working directory. If this code is invoked while OMEN is running from its own repository, the Git operations can stage or commit OMEN files instead of the generated project.

### 2. Go scaffolding runs in the wrong directory

The Go path creates `project_path`, then runs:

```rust
go mod init project
```

without setting `current_dir(project_path)`. This would create or modify Go module files in the OMEN process working directory, not inside the intended generated project.

### 3. The brief argument is ignored

`generate(project_root, brief, stack_name)` receives a `Brief`, but does not use it.

Consequences:

- The output project directory is hardcoded to `new_project`.
- `brief.project_name` is ignored.
- The provided brief is not written into the generated project.
- The compiler warning correctly identifies the unused argument.

### 4. Brief copying is incomplete

The scaffold flow only copies `project_root/.omen/brief.yaml` if that file already exists.

This is weaker than the API shape implies. Since `generate` receives `&Brief`, it should write that exact brief into the generated project's `.omen/brief.yaml`, or fail if serialization fails.

### 5. The stack selection work remains incomplete

`StackSelectionPresenter` was added, but:

- The renderer uses fixed padding and malformed rationale rows.
- Long project names, stack names, or rationales will break the box layout.
- `StackSelectionEngine::select_stacks` still ignores the brief and returns only two choices.
- ADR 0016 requires exactly three stack choices plus a custom option.

### 6. Greenfield is still not agent-callable

`src/agent/tools.rs` exposes `pub mod greenfield`, but the tool registry does not register a greenfield tool.

There is still no `Tool` implementation, schema, or registry entry in `src/agent/tools/registry/construction.rs`. The module compiles, but the agent cannot call a greenfield pipeline tool.

### 7. The export shows repeated failed correction loops

The session export records multiple failed `selfmod_apply` attempts for `scaffold.rs`, mostly from invalid `Command` construction and accidental method chaining on futures/results. Rollback protected the repository, but the repeated pattern shows the model was patching by trial and error rather than reasoning from the Rust API.

The final version compiles only after several validation failures; compilation success should not be treated as evidence of behavior safety.

## Recommendation

Do not merge the current greenfield patch as-is.

Before accepting this work:

1. Remove `error.log` from the patch.
2. Fix whitespace failures from `git diff --check`.
3. Rewrite `ScaffoldGenerator` so every side-effectful command is scoped to the generated project directory using `Command::current_dir` or `git -C`.
4. Use `brief.project_name` for the project directory after validating it as a safe path segment.
5. Serialize the provided `Brief` into the generated project's `.omen/brief.yaml`.
6. Add tests for command construction/path scoping before allowing any scaffold code to run real commands.
7. Decide whether greenfield should remain internal helper code or become an actual registered `Tool`; if it should be callable, add a proper `Tool` implementation and registry entry.

Until those fixes land, this work should be treated as exploratory scaffolding only.
