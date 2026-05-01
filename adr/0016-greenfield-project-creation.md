<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0016: Greenfield Project Creation

- Status: Proposed (2026-04-12)
- Owners: repo maintainers
- Related:
  - ADR 0005 (Phase 5 Self-Modification Surgicality — selfmod loop)
  - ADR 0015 (External Codebase Operations — the handoff point)
  - ADR 0013 (Multi-Agent Workflows — Supervisor/Specialist/Verifier applicable here)

---

## Context

ADR 0005 covers OMEN modifying its own source. ADR 0015 covers OMEN operating on an existing
foreign codebase. Neither covers the case where the user wants to create something new: a CLI
tool, a web service, a library, a game, a firmware image. The starting state is an empty
directory, not an existing codebase to fingerprint or a diff to apply.

Greenfield creation is fundamentally different from modification in three ways:

1. **No existing structure to read.** The fingerprint pass (ADR 0015) has nothing to analyse.
   Architecture is *chosen*, not detected.
2. **No pre-existing validation oracle.** The selfmod loop (ADR 0005) validates against
   `cargo test`. In greenfield, the tests are written alongside the code; the oracle is
   constructed incrementally.
3. **Requirements are implicit.** The user says "build me a REST API" or "write a tool that
   does X". Before any code is written, that must be converted into a concrete brief with
   enough specificity to make stack and architecture decisions.

This ADR defines the four-phase greenfield pipeline: brief → stack selection → scaffold →
iterative build.

---

## Decisions

### Phase 1: Requirements Brief

Before any code is written, OMEN produces a structured brief by eliciting answers to a fixed
set of questions. The brief is not a free-form prompt — it is a machine-readable document that
drives Phase 2 decisions.

**Brief schema:**

```yaml
project_name: "my-tool"
description: "one sentence"
target_platform: [linux | windows | macos | web | embedded | cross-platform]
primary_use: [cli | web-service | library | desktop-app | firmware | other]
performance_requirements: [none | moderate | high | real-time]
existing_integrations: []     # APIs, databases, file formats the project must speak to
constraints:
  language_preference: null   # null = OMEN chooses; set to override Phase 2
  must_use: []                # specific libraries, frameworks, or tools required
  must_avoid: []              # e.g. "no GPL dependencies", "no Node.js"
success_criteria: []          # verifiable statements: "binary under 5 MB", "p99 < 10ms"
```

The brief is saved as `.omen/brief.yaml` in the project root and is the authoritative record
of what was asked for. It is versioned; if requirements change mid-project, the brief is
updated and a new Phase 2 selection is optionally triggered.

OMEN produces the brief through targeted questions — not a blank prompt. If `language_preference`
or `must_use` constraints are pre-set, Phase 2 options are filtered accordingly.

### Phase 1b: Research

After the brief is written and before the stack selection menu is shown, OMEN runs the
`gpt-researcher` loop against the project domain. The goal is to ground stack and architecture
recommendations in current literature rather than relying solely on the static compatibility
matrix (which reflects the state of the ecosystem at authoring time, not today).

**Trigger condition:** Phase 1b runs automatically after `.omen/brief.yaml` is written.
Exception: if all `constraints.must_use` fields are fully specified and `language_preference`
is set, there is no meaningful stack choice to inform — research is skipped with a notice.

**Queries derived from the brief:**
1. A primary query from `description` + `primary_use` + `performance_requirements`:
   e.g. *"high-performance async REST API frameworks 2025 benchmarks"*
2. One secondary query per `existing_integrations` entry:
   e.g. *"Rust PostgreSQL async driver 2025 production readiness"*
3. A domain-specific query from `success_criteria` where a criterion names a non-obvious
   constraint:
   e.g. *"binary size under 5 MB Rust techniques 2025"*

**Scope limit (bounded research):**
```yaml
research:
  max_queries: 3          # default; overridable in omen.yaml
  max_time_seconds: 60    # wall-clock cap per research phase
  cache_ttl_days: 7       # re-use library entries newer than this
```
These defaults prevent unbounded web search before the user sees the selection menu. If the
time limit is reached mid-query, partial results are used and a notice is emitted.

**Output — `.omen/research.yaml`:**
```yaml
queries_run: 3
sources_retrieved: 12
findings:
  - topic: "async Rust web frameworks 2025"
    summary: "Axum 0.8 now stable; Actix-web 4 remains popular for throughput-first workloads;
              Loco (Rails-for-Rust) is a new high-level entry with opinionated defaults."
    relevance: "high — matches web-service + high-performance brief"
    citations:
      - url: "..."
        title: "..."
  - topic: "connection pool sizing for async REST APIs"
    summary: "Pool saturation at high concurrency is the leading cause of p99 regression;
              deadpool and bb8 are the dominant async pool crates."
    relevance: "medium"
    citations: [...]
library_entries_added: 3
```

**How Phase 2 uses this output:**
The ★ Recommended choice and its rationale are informed by both the static compatibility
matrix and `research.yaml`. Where a finding is directly relevant, the rationale line cites
it: *"Axum 0.8 (stable as of 2025-Q1; latest benchmarks show 2× Actix throughput at p99 for
this workload profile)."* If no relevant finding exists for a choice, the rationale falls
back to the static matrix entry unchanged.

### Phase 2: Stack Selection — Structured Choice Presentation

Given the brief, OMEN proposes exactly **three stacks** and one open slot:

```
┌─────────────────────────────────────────────────────────────────────┐
│  Stack selection for: my-tool                                       │
│                                                                     │
│  [1] ★ Rust + Clap + Tokio                                          │
│      Best fit: high-performance CLI with async I/O; matches your    │
│      "real-time" requirement and cross-platform constraint.         │
│                                                                     │
│  [2]  Python + Click + asyncio                                      │
│      Fastest to prototype; large stdlib for your integration list;  │
│      lower performance ceiling.                                     │
│                                                                     │
│  [3]  Go + Cobra                                                     │
│      Single static binary, excellent cross-compilation; smaller     │
│      ecosystem than Rust for your specific integrations.            │
│                                                                     │
│  [4]  Enter a different stack                                        │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

**Rules for the three choices:**
- Exactly one choice is marked `★ Recommended`. The recommended choice is the one that best
  satisfies the brief's `target_platform`, `performance_requirements`, and `constraints`.
  If the user has a `language_preference`, that stack is automatically recommended.
- Each choice has a single-line rationale explaining *why this choice* and *its trade-off*
  relative to the recommended option.
- Choices are ordered: recommended first, then the two strongest alternatives.
- The three choices are never arbitrary — they are drawn from a curated compatibility matrix
  keyed on `primary_use` × `performance_requirements` × `target_platform`.

**Option 4 — user input:**
The user types a stack description. OMEN validates it against the brief's `must_avoid` and
`constraints` list, then proceeds as if it were a confirmed choice. If conflicts are detected,
OMEN flags them and asks for confirmation before proceeding.

**Rationale for this structure (vs. open-ended):**
An open prompt produces either an under-specified answer ("use Python") or an over-specified
one ("use FastAPI with Pydantic v2 and PostgreSQL via asyncpg"). The three-choice format forces
OMEN to reason about the brief before presenting options, surfaces the trade-offs explicitly,
and keeps the human in the decision loop at the highest-leverage point. This mirrors how the
Codex agent presents option sets: bounded, reasoned, with a clear recommendation rather than
a menu of equal alternatives.

### Phase 3: Scaffold

Once a stack is confirmed, OMEN generates the minimal working skeleton:

1. **Project initialisation** — run the canonical scaffolding command for the chosen stack:
   `cargo new`, `npm init`, `go mod init`, `cookiecutter`, `django-admin startproject`, etc.
2. **Baseline CI/test hook** — create a minimal test file and confirm `<build_command>` and
   `<test_command>` both exit 0. These become the `target.build_command` and
   `target.test_command` for the selfmod loop.
3. **Brief embedding** — copy `.omen/brief.yaml` into the project root. Add `.omen/` to
   `.gitignore` (runtime state) but not `brief.yaml` (project record).
4. **Initial commit** — the scaffold is committed before any feature work begins. This is the
   baseline the selfmod rollback can return to.

The scaffold phase intentionally produces *less* than the user asked for. A single `main.rs`
that prints "hello" and passes `cargo test` is a better scaffold than a half-finished feature.
The selfmod loop handles growth; the scaffold handles existence.

**Stub test generation:**
OMEN generates a stub test for each success criterion in the brief:

```rust
#[test]
#[ignore]  // removed when the criterion is met
fn binary_under_5mb() {
    // TODO: assert binary size
}
```

These stubs serve as a checklist. As implementation proceeds, each `#[ignore]` is removed and
the assertion filled in. The selfmod loop's validation gate catches regressions.

### Phase 4: Iterative Build

From this point, the selfmod loop (ADR 0005) runs on the new project with `target_root` set to
the project directory and `validate_command` set to the stack's test command. This is identical
to ADR 0015 semantics for a target workspace.

**Oracle construction during iteration:**
Because tests are written alongside code, the validation oracle is incomplete early in the
build. OMEN follows this discipline:
- A failing assertion is **never** removed to make a test pass — it is fixed or deferred with
  `#[ignore]` + a note.
- The `#[ignore]` count in the test suite is tracked as a progress metric alongside test pass
  rate.
- Success criteria from the brief map 1:1 to de-`ignore`d tests. The project is not considered
  complete until all brief criteria are represented by active (non-ignored) passing tests.

**Handoff to ADR 0015:**
Once the project has a passing CI run and a committed test suite, it transitions to "existing
codebase" semantics. From that point, ADR 0015's fingerprinting, tool selection, and target
workspace model apply. The brief is retained as part of the codebase's `.omen/` record and
informs future analysis (what was the original intent, what constraints were set).

---

## Stack Compatibility Matrix (seed)

The Phase 2 recommendation engine draws from this matrix. It is extended as new stacks are
validated.

| Use case | Performance | Platform | Recommended | Alternatives |
|----------|-------------|----------|-------------|--------------|
| CLI tool | high | cross-platform | Rust + Clap | Go + Cobra, Python + Click |
| CLI tool | moderate | cross-platform | Go + Cobra | Rust + Clap, Python + Click |
| CLI tool | none | linux | Python + Click | Go + Cobra, Bash |
| Web service | high | linux | Rust + Axum | Go + Chi, Python + FastAPI |
| Web service | moderate | linux | Go + Chi | Python + FastAPI, Rust + Axum |
| Web service | none | any | Python + FastAPI | Node + Express, Go + Chi |
| Library | high | cross-platform | Rust | C + CMake, Go |
| Library | moderate | cross-platform | Go | Rust, Python |
| Desktop app | moderate | cross-platform | Rust + Tauri | Electron, Qt/C++ |
| Desktop app | moderate | linux | Rust + Tauri | GTK4/Rust, Qt/C++ |
| Firmware | real-time | embedded | Rust + Embassy | C + FreeRTOS, Zephyr/C |
| Website (static) | none | web | Zola | Hugo, Astro |
| Website (dynamic) | moderate | web | SvelteKit | Next.js, Astro |

---

## Research Library

The research library is a persistent, indexed knowledge base stored in OMEN's data directory
(separate from any project workspace). It accumulates across projects and sessions.

**Storage model:**
Each finding is stored as a document node in the graph store (`graph_files` / `graph_symbols`
schema extended with a `research_entries` table). A node records: query text, summary,
domain tags, citations (URL + title), and timestamp. Edges in `graph_edges` connect related
concepts across entries.

**Deduplication:**
Query text + source URL form a deterministic UUID (the same approach used by `docs_ingest`
for idempotent vector upserts). Re-running a query against the same source updates the
summary and timestamp; it does not create a duplicate node.

**Cache and refresh:**
Before dispatching web queries, OMEN checks for library entries matching the derived query
that are newer than `research.cache_ttl_days` (default 7). Fresh entries are injected into
Phase 1b output directly; stale entries trigger a background refresh.

**Cross-domain synthesis:**
Graph edges connect concepts across domain boundaries. A biology node on "CRISPR off-target
reduction via ML screening" may acquire an edge to a software node on "probabilistic set
membership data structures" via a shared concept edge labelled "approximate membership
testing". These cross-domain edges emerge from semantic similarity scoring during ingestion —
not from explicit tagging.

Over time this produces a graph where a query about bioinformatics compression surfaces
relevant software engineering literature, and vice versa. The synthesis path is the same
`codebase_search` and `docs_semantic_search` machinery used for code analysis; the research
library is just another indexed corpus.

### Side Effects to Monitor

The research library is domain-agnostic. When a user asks OMEN to create *"a tool for
analysing genomic variant data"*, gpt-researcher ingests genomics literature. Over many
sessions spanning diverse domains, OMEN accumulates a cross-referenced corpus that may
include biology, medicine, chemistry, materials science, economics, and other fields
alongside its software knowledge.

Two implications follow:

1. **Emergent cross-domain linking.** OMEN may surface connections a domain expert would not
   see — for example: a compression algorithm from bioinformatics (FASTQ run-length encoding)
   applied to structured log storage; a statistical method from epidemiology (survival
   analysis) applied to A/B test duration planning; a circuit-breaker pattern from electrical
   engineering applied to distributed systems reliability. These are not retrieved because
   someone labelled them as analogous — they emerge from shared concept edges in the graph.

2. **Scientific inquiry as a first-class use case.** Some users will use OMEN not primarily
   to build software but to conduct structured research: literature synthesis, hypothesis
   generation, cross-domain gap analysis. The architecture supports this. It should be
   acknowledged explicitly rather than treated as an edge case. The research library + graph
   synthesis path is the enabling mechanism; the greenfield project creation pipeline is
   simply the first context where it is exercised systematically.

OMEN does not need to be modified to support these use cases — the library and graph store
generalise naturally. The note here is for maintainers: be aware that the corpus will grow
beyond software topics, and that the cross-domain edge density is a feature, not a bug.

---

## Non-Goals

- Generating complete applications in a single shot — the loop is iterative by design
- Replacing the user's judgment on stack selection — Phase 2 informs, the user decides
- Replacing the static compatibility matrix with research output — the matrix is the floor;
  research findings are supplemental signal that may override specific entries
- Supporting every possible stack — the compatibility matrix is curated, not exhaustive
- Automated deployment or CI/CD pipeline generation — out of scope for this ADR
- Exhaustive literature review — Phase 1b is bounded by `max_queries` and `max_time_seconds`;
  deep research is a separate workflow, not a prerequisite to scaffolding

---

## Success Criteria

- OMEN can produce a `brief.yaml` from a user's description via targeted questions
- `gpt-researcher` runs automatically after Brief completion; `.omen/research.yaml` is
  produced with at least one finding when the domain is non-trivial
- Research findings are stored as indexed nodes in the graph store; cross-domain edges
  emerge from semantic similarity when entries from distinct domains are present
- Phase 2 presents exactly three stacks + open input, with one recommendation and one-line
  rationale for each — rationale cites research findings where available
- The scaffold phase produces a project that builds and passes an empty test suite before
  feature work begins
- The selfmod loop runs on the new project using the stack's test command as the oracle
- All success criteria from the brief are represented as tests before the project is
  considered complete

---

## Implementation Notes (rolling)

*This section updated as implementation proceeds.*

- 2026-04-12: ADR proposed. Three-choice + recommendation + user-input structure defined for
  Phase 2, modelled on the Codex agent option-presentation pattern. Stack compatibility matrix
  seeded with common use cases. Handoff to ADR 0015 at first passing CI run.
- 2026-04-12: Phase 1b (Research) added. `gpt-researcher` loop inserted between Brief and
  Stack Selection. Persistent research library defined (graph store nodes + cross-domain
  edges). Side Effects to Monitor section added: domain-agnostic corpus accumulation and
  emergent cross-domain linking identified as intended properties, not edge cases.
