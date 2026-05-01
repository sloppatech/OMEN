# OMEN — Compositional AI-First Architecture

> **Historical design document.** This file records an early aspirational architecture
> (component library + TOML schemas + two-phase retrieval) that was largely not built
> as described. The implemented architecture is **ARCHON** — documented in
> `README_AI_GEN.md` and the ADRs in `adr/`. This document is retained because the
> design philosophy (externalize what a human would internalize; retrieval over
> generation) still informs OMEN's direction, but the concrete structures here
> (component schemas, knowledge base entries, directory layout) do not reflect the
> current codebase.

---

## Philosophy

Traditional software architecture is designed around a human developer who maintains a persistent mental model of the entire system. The human reads documentation once, internalizes patterns, and carries implicit knowledge across sessions. This assumption breaks entirely for a local AI agent with a limited context window and no persistence between invocations.

An AI-first architecture externalizes what a human would internalize. Instead of a monolithic system held together by shared understanding, it is an assembly of verified, self-contained components retrieved on demand. The system does not require the model to hold the whole in mind — it requires only that the model can find and correctly apply the right piece.

The result is a system that compounds in capability over time: every successful operation enriches the library it draws from, and retrieval progressively replaces generation as the library matures.

---

## Core Constraints Being Designed Around

- **Context window is working memory** — anything not in context does not exist for that invocation
- **Attention degrades over long contexts** — early information gets functionally lost even if technically present
- **No persistence between calls** — every invocation starts cold, with no memory of prior sessions unless explicitly injected
- **Generation is expensive and uncertain** — retrieval of verified components is cheaper and more reliable

---

## System Layers

```
┌─────────────────────────────────────────────┐
│                  OMEN Agent                  │
│         (Devstral / Qwen3.5 backbone)        │
├─────────────────────────────────────────────┤
│              Retrieval Layer                 │
│   Qdrant (vectors) + SQL (structured meta)   │
├──────────────┬──────────────┬───────────────┤
│  Component   │  Knowledge   │    Memory      │
│   Library    │     Base     │    Store       │
├──────────────┴──────────────┴───────────────┤
│              Tool Call Harness               │
│     (schema validation, retry, logging)      │
├─────────────────────────────────────────────┤
│           External Services (SBC)            │
│        SearXNG · Qdrant · mem0               │
└─────────────────────────────────────────────┘
```

---

## Component Library

### What a Component Is

A component is the atomic unit of the system. It maps to **one conceptual operation** — not necessarily one function, but one idea. A retry wrapper is one component. An HTTP client with retry, auth, and pagination is three components that happen to be related.

Every component is stored at two granularities:

- **Fine-grained**: the single operation, maximally reusable
- **Composite**: a verified assembly of fine-grained components that solves a recurring higher-level pattern

### Component Schema

Every component entry in the store has this structure:

```toml
[component]
id = "retry_with_backoff"
name = "Retry with Exponential Backoff"
purpose = "Wraps any fallible async operation with exponential backoff and jitter"
language = "rust"

[component.interface]
inputs = [
  "operation: async Fn() -> Result<T, E>",
  "max_attempts: u32",
  "base_delay: Duration"
]
outputs = ["Result<T, RetryError<E>>"]
constraints = [
  "operation must be idempotent",
  "T must be Send + 'static",
  "E must implement std::error::Error"
]

[component.metadata]
patterns_used = ["exponential_backoff", "jitter"]
related_error_codes = ["E0277", "E0499"]
crates = ["tokio", "rand"]
provenance = "adapted from tokio examples"
verified = true
test_id = "retry_with_backoff_test"

[component.description_embedding_source]
# This field is what gets embedded into Qdrant — not the code
text = """
Async retry wrapper with exponential backoff. Use when an operation
may fail transiently and should be retried with increasing delays.
Handles jitter to prevent thundering herd. Requires idempotent operation.
"""
```

The **description is what gets embedded and searched**. The code is fetched only after the description matches the query. This two-phase approach keeps retrieval cheap.

### Component Design Rules

**Self-containment** — a component must be understandable and usable from its own schema alone. No implicit dependency on global state or assumed surrounding context. In Rust this maps naturally to trait-bounded interfaces: the component declares exactly what it needs via bounds, nothing more.

**Description precision** — the description must match the actual use case vocabulary, not implementation vocabulary. Write descriptions as a senior developer would phrase a task ("retry a fallible async call") not as an implementer would ("exponential backoff with jitter algorithm").

**Verified flag** — a component is only marked `verified = true` after its unit test passes. Unverified components are stored but ranked lower in retrieval and flagged in the injected context.

**Immutability of verified components** — once verified, a component is not edited in place. A new version is created. The old version remains retrievable by id. This preserves the validity of any integration that depended on the prior version.

---

## Knowledge Base

Separate from the component library. Stores **distilled decision rules** extracted from authoritative sources — not the source material itself.

The transformation is: book → extractable heuristics. Sedgewick on quicksort is 40 pages. The knowledge base entry is:

```toml
[knowledge]
id = "sort_quicksort"
topic = "algorithm selection: quicksort"
source = "Sedgewick, Algorithms 4th ed."

decision_rules = [
  "prefer when average case matters more than worst case",
  "prefer when memory is constrained (in-place)",
  "avoid when input may be nearly sorted without shuffle",
  "avoid when stability is required",
  "average O(n log n), worst case O(n²) on sorted input"
]

tags = ["sorting", "algorithm-selection", "performance"]
```

### Recommended Sources to Process

- **Sedgewick** — algorithm selection heuristics
- **A Philosophy of Software Design** (Ousterhout) — module depth, complexity management
- **Designing Data-Intensive Applications** (Kleppmann) — storage and retrieval trade-offs
- **Rust API Guidelines** — already structured as rules, minimal processing needed
- **Rust Reference E-codes** — compiler error taxonomy, index by error code directly

---

## Memory Store

Three tiers, each with different retrieval characteristics:

**Working memory** — current task state, serialized as structured JSON after each tool call. If a session is interrupted, the agent rehydrates from JSON rather than conversation history. Cheap and fast.

**Episodic memory** — summarized session logs. After session completion, a summarization pass extracts: what was accomplished, what decisions were made, what was left unfinished. Stored as dated entries, retrieved by semantic similarity to current task.

**Factual memory** — always-true project facts. Language, entry points, conventions, user preferences. Stored as a small TOML that is always prepended to context. Hard limit: 200 tokens. Ruthlessly pruned.

---

## Retrieval Layer

All three stores share the same retrieval primitive: embed a query, find relevant chunks by cosine similarity in Qdrant, fetch full entries by id from SQL.

### Two-Phase Retrieval

**Discovery** — embed the task description, retrieve top-10 descriptions only (~500 tokens total). The model identifies which 2-3 are actually needed.

**Fetch** — pull full component entries for only those items (~300 tokens each).

This replicates how a human uses documentation: scan the index, read only what you need.

### Tool Interface

```
search_components(query, language?, top_k=10) -> [(id, description, verified)]
get_component(id) -> full_entry_with_code
search_knowledge(query, top_k=5) -> [(id, decision_rules)]
search_memory(query, tier?) -> [(id, summary)]
get_memory(id) -> full_entry
store_component(entry) -> id
store_memory(entry, tier) -> id
```

---

## Testing Architecture

### Three Test Boundaries

**1. Component Unit Tests**

Test each component in complete isolation. The stored description is the spec being tested against. If the description says X and the test falsifies X, either the description or the code is wrong.

```
tests/
  unit/
    retry_backoff_test.rs
    doc_retrieval_test.rs
    http_client_test.rs
```

Properties to assert per component:
- Correct output for valid inputs
- Correct error type for invalid inputs
- Constraint violations are caught (not silently passed)
- Idempotency where claimed
- No side effects outside declared scope

A component is only marked `verified = true` in the store after its unit test suite passes in CI.

**2. Integration Tests**

Test assembled pipelines — components talking to each other through the tool harness. This is where emergent failures live: correct components interacting incorrectly, async timing issues, context bleed between tool calls.

```
tests/
  integration/
    pipeline_architecture_to_code.rs   ← full three-stage pipeline
    memory_round_trip.rs               ← store → retrieve → inject
    tool_harness_retry.rs              ← malformed call → error feedback → retry
```

Integration tests use real Qdrant and real tool calls. They are slower and run separately from unit tests. They test the *wiring*, not the components themselves.

**3. Retrieval Tests**

The AI-specific layer that traditional software doesn't have. Tests that given a task description, the retrieval surface returns the correct component as top result.

```
tests/
  retrieval/
    component_lookup.rs
```

Structure of a retrieval assertion:

```rust
#[test]
fn retry_async_operation_retrieves_correct_component() {
    let results = search_components("retry a failing async HTTP call", "rust", 1);
    assert_eq!(results[0].id, "retry_with_backoff");
}
```

Run retrieval tests whenever new components are added to catch collision (a new component displacing a correct existing one) and description drift (a description that made sense with 10 components stops working with 100).

### Test Execution Order

```
unit tests     →  fast, always run, gate on verified flag
integration    →  slower, run on pipeline changes
retrieval      →  run on library changes (add/modify components)
```

---

## The Compounding Property

The system's capability ceiling rises with use because:

**Library density** shifts the generation/retrieval ratio over time. Generation is expensive and uncertain. Retrieval is cheap and verified. As more problems become solvable by retrieval, the system gets faster and more reliable simultaneously.

**Description refinement** happens naturally — retrieval tests reveal which descriptions work and which don't. The embedding space gets progressively better mapped to actual usage patterns.

**Pattern emergence** — retrieval tests will show which components cluster together. Clusters become composite component candidates. The library develops a vocabulary that reflects actual usage, not generic training data.

**Failure corpus** — every interesting failure, once fixed, becomes a component or a knowledge entry. The system accumulates scar tissue productively.

### The Maintenance Requirement

This only compounds if the loop is closed. After every successful project:

1. Identify components generated during the session that aren't yet in the library
2. Write their unit tests
3. On passing, store with `verified = true`
4. Run retrieval tests to check for collision
5. Update episodic memory with session summary

The system gets better only if the library is treated as a first-class artifact. This is a habit requirement, not a technical one.

---

## Directory Layout

```
omen/
  src/
    harness/          ← tool call loop, schema validation, retry, logging
    retrieval/        ← Qdrant client, two-phase search, embedding
    memory/           ← working/episodic/factual memory management
    pipeline/         ← architecture → code → review stage definitions
  store/
    components/       ← TOML component entries (source of truth)
    knowledge/        ← TOML knowledge entries
    embeddings/       ← Qdrant collections (generated, not edited directly)
  tests/
    unit/
    integration/
    retrieval/
  docs/
    raiding-targets.md
    omen-architecture.md   ← this file
```

---

## Guiding Principle

The human provides architecture, judgment, and closes the feedback loop. The model provides speed, pattern recall, and execution of bounded tasks. The library is the accumulated product of their collaboration. Neither the model nor the human alone produces the compounding effect — it emerges from the discipline of the loop.

Build the retrieval layer well before the library gets large. The habit forms around the tooling.
