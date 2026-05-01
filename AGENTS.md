# AGENTS.md — Architectural Guidance for AI Agents

This document describes the structural principles of this codebase. Read it before adding any new functionality. Its purpose is to prevent the gradual accumulation of code that violates those principles — a process that tends to accelerate when many agents contribute incrementally.

---

## The Archon Pattern (non-negotiable)

All state in this application flows through a single, append-only state machine:

```
Event published to EventBus
  → ArchonManager applies it to ArchonState
  → StateSynced event → UI redraws
```

**The UI never mutates state directly.** It publishes events and observes the result. If you are writing code that reaches into shared state and modifies it from outside this loop, you are breaking the invariant. Route the change through an `AppEvent` or `AgentCommand` instead.

Every event is audit-logged to JSONL. This is not optional plumbing — it is the replay and observability surface.

---

## File Size and Cohesion

**Keep files small and single-purpose.** A file that does one thing can be understood, tested, and replaced in isolation. A file that does three things in 1,500 lines cannot.

When a file grows past ~400 lines, treat it as a signal that it has taken on more than one responsibility. The right response is to extract the secondary concern into its own module — not to keep adding to the existing file because it is already big.

A good module:
- Has a name that is a noun or a verb phrase describing exactly one concept
- Imports from the rest of the system but is not imported *by* most of it
- Can be read top-to-bottom in a single sitting

---

## Separation of Concerns

Each layer in this codebase has a defined role. Do not collapse layers together when adding features:

| Layer | Job | What it must NOT do |
|---|---|---|
| UI widgets | Render state, capture input | Mutate state, call LLM, execute tools |
| Event/command enums | Name things that can happen | Contain logic |
| State machine (`ArchonState`) | Apply events, hold truth | Perform I/O or side effects |
| CommandBus | Orchestrate execution | Own persistent state |
| Tools | Do one external action each | Know about each other |
| Providers / adapters | Wrap external systems | Know about application state |

When you are adding a feature and feel the urge to put logic in the wrong layer because it is convenient, stop. The convenience is always short-term; the coupling is permanent.

---

## Enum-Driven Boundaries

New capabilities enter the system through enums, not through direct calls:

- **`AppEvent`** — something that happened (domain, UI, system)
- **`AgentCommand`** — something that should be executed

Adding a capability means adding a variant to the right enum, then wiring it up in the appropriate dispatcher. This keeps the boundary explicit and grep-able. Do not add new direct function calls across layer boundaries when an enum variant would serve the same purpose.

---

## Trait-Based Providers

All external integrations (LLM backends, storage, indexing, vector search) implement a trait defined in one place. A new backend is a new `impl`, registered once. Callers depend on the trait, not the concrete type.

Do not reach past the trait to access provider-specific behavior in general-purpose code. If you need provider-specific behavior, either extend the trait or add a separate, explicitly typed code path.

---

## Tools Are Independent Units

Each tool does exactly one external action. Tools do not call other tools. Tools do not share mutable state with each other. A tool receives input, performs its action, and returns a result string.

Group related tools under a subdirectory named for the concern (filesystem operations together, shell operations together, memory operations together). The directory name is the contract: everything inside it belongs to that concern.

---

## What "Adding a Feature" Looks Like

1. Define the event or command variant that names the new capability.
2. Add a handler in the appropriate dispatcher (`ArchonManager` for state effects, `CommandBus` for execution).
3. If the feature requires external I/O, write a tool or extend a provider — not inline in the dispatcher.
4. If the feature requires new UI, add a widget or a focused submodule — not inside an existing large file.
5. Wire it through the registry if it requires a new provider.

If your implementation does not fit this shape, the design likely needs revisiting before the code is written.

---

## Things to Avoid

- **Monolithic files.** A file that handles input, rendering, state mutation, and I/O in one place is a maintenance liability and a merge conflict magnet.
- **Direct state mutation from the UI layer.** Always publish an event.
- **Tools that know about other tools.** Compose at the command level, not the tool level.
- **Adding logic to enum definitions.** Enums name things. Logic goes in handlers.
- **Bypassing the trait layer.** Downcasting a provider to access concrete methods in general code is a sign the abstraction is wrong.
- **Growing an existing file past its scope.** When in doubt, create a new module.
