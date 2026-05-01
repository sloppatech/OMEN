# OMEN Experiments

Structured records of SML (Self-Modification Loop) benchmark runs and other
empirical evaluations. Each file documents a single experiment: task definition,
session log, failure taxonomy, infrastructure changes triggered, and open items.

## Index

| ID | Title | Status | Date |
|---|---|---|---|
| [EXP 001](EXP_001_menu_toggle_benchmark.md) | Menu Toggle Benchmark — SML Closed-Loop Evaluation | Concluded (partial) | 2026-04-10 |

## Conventions

- One file per experiment, named `EXP_NNN_short_title.md`.
- Status: `Active` / `Concluded` / `Concluded (partial)`.
- Every experiment references the ADRs it motivates or validates.
- Failure classes are named globally (Class A–G, including E-sub; see EXP 001)
  so cross-experiment comparisons are possible.
