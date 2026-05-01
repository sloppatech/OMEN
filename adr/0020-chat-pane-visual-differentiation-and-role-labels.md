<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0020: Chat Pane Visual Differentiation and Role Label Coherence

- Status: Implemented (2026-04-17) — Parts A, B, and C shipped
- Owners: repo maintainers
- Related:
  - ADR 0001 (Archon Sovereign Core)
  - ADR 0017 (Customizable Buddy/Companion Surface)
  - ADR 0019 (Sycophancy Guard and Epistemic Policy)

---

## Implementation note

Implemented on 2026-04-17.

- Part A shipped: chat history now renders as per-message blocks with role headers,
  themed backgrounds, left padding, and updated history scroll/navigation arithmetic.
- Part B shipped: human-visible assistant labels in the chat pane now read `OMEN`.
- Part C shipped: LLM-visible conversation messages receive idempotent `USER:` / `OMEN:`
  content prefixes for provenance clarity.

## Context

The chat pane renders conversation history as a single flat markdown string, with messages
separated by a role label and a blank line:

```
USER:
<content>

ASSISTANT:
<content>
```

Two separate problems are present:

### 1. No visual differentiation between user and assistant turns

User and assistant messages are rendered identically — same foreground color, same background,
same indentation. In a long conversation the boundary between turns is only signalled by the
role label and a blank line. This is tiring to scan and easy to misread.

The problem is especially noticeable:

- when the assistant produces multi-paragraph output (the next `USER:` label can be several
  screenfuls away),
- when the user sends a short single-line message (the visual weight is wildly asymmetric),
- when scrolling backwards through history (labels scroll out of view and you lose track of
  who is speaking).

### 2. Label incoherence — "ASSISTANT" vs OMEN identity

The role label shown in the chat pane (`ASSISTANT`) does not match the agent's actual name
(`OMEN`). This is purely cosmetic but breaks the consistent identity established elsewhere
in the UI (title bar, status line, system prompt, etc.).

The same label is also relevant to LLM-visible content. When the LLM operates on its own
conversation history for meta-tasks (e.g., "summarise the session", "make a profile of the
user"), it receives messages with role fields (`user` / `assistant` in the API), but the
content itself carries no visible attribution label. This means the LLM must infer provenance
from the API role field alone, which it does not always apply correctly — as observed in the
session b0d1ab55 "profile conflation" failure (see ADR 0019): Gemma attributed its own
analytical contributions to the user because it failed to track whose content was whose during
the meta-analysis task.

Injecting explicit `USER:` / `OMEN:` labels into the content of messages as sent to the LLM
makes provenance deterministically visible inside the token stream, rather than relying on
the chat template's role attribution.

---

## Decision

### Part A — Visual differentiation in the chat pane

Replace the current flat-string rendering approach with a per-message block rendering model.
Each message is rendered as a visually distinct region with:

1. A themed background color block that spans the full inner width of the pane.
2. A short, styled role header (`USER` / `OMEN`) with a contrasting accent.
3. A consistent left-side padding of 1 character to create a visual indent.
4. A 1-line spacer row between messages.

Concrete color targets (actual palette values deferred to theme integration):
- **User messages**: subtly lighter or tinted background (e.g., dim blue wash); `USER` label
  in the theme's accent/highlight color.
- **OMEN messages**: default terminal background (or slightly darker); `OMEN` label in a
  distinct accent (e.g., green or cyan, matching the existing brand color).

The existing Ratatui `Paragraph` + single-string approach cannot easily express per-region
background fills. The preferred replacement is a sequence of `Paragraph` widgets rendered
via `frame.render_widget` at computed y-offsets within the chat inner area, one per message.
Scroll arithmetic must be updated to account for this change (currently uses
`rendered_line_count` on the flat string; the new model must sum per-message line heights).

### Part B — Rename label: ASSISTANT → OMEN

In `src/app_core/state/input_pane.rs::ensure_history_cache`, replace:

```rust
let label = msg.role.to_uppercase();
```

with role-aware mapping:

```rust
let label = match msg.role.as_str() {
    "assistant" => "OMEN".to_string(),
    other => other.to_uppercase(),
};
```

This change is one line and ships independently of Part A.

### Part C — Inject role labels into LLM-visible message content

In `src/agent/session/prompt_assembly.rs::messages_for_llm`, after the full message list is
assembled (just before returning), apply a label-injection pass to user and assistant messages:

```rust
// Inject visible role attribution for meta-task provenance tracking.
for msg in &mut messages_out {
    match msg.role.as_str() {
        "user" => {
            if !msg.content.starts_with("USER:") {
                msg.content = format!("USER: {}", msg.content);
            }
        }
        "assistant" => {
            if !msg.content.starts_with("OMEN:") {
                msg.content = format!("OMEN: {}", msg.content);
            }
        }
        _ => {}
    }
}
```

Guard with `!starts_with` for idempotency. Do **not** modify `self.history`; only the
`messages_out` vector returned to the LLM is affected. This preserves the canonical history
and prevents label accumulation across turns.

The injection is unconditional (no new config flag). It is a formatting change, not a policy
change, and its benefit (provenance clarity) applies to every meta-task the LLM might perform.

---

## Implementation plan (incremental)

Each step is independently shippable.

### Step 1 — Label rename (Part B)

One-line change in `input_pane.rs`. Ships immediately, no architectural risk.

### Step 2 — LLM content labels (Part C)

Single pass in `messages_for_llm`. Ships independently, no UI impact. Verifiable via
unit test: given a two-turn history (one user, one assistant), assert the returned messages
have `USER:` / `OMEN:` prefixes on their content.

### Step 3 — Per-message visual blocks (Part A)

Requires refactoring `draw_chat` in `src/ui/render/panes.rs`:

1. Change function signature to accept `&[Message]` instead of `&str`.
2. For each visible message, compute its rendered line height using the existing
   `rendered_line_count` helper (applied per-message content, not the flat concat).
3. Accumulate y-offsets; render each message block as a `Paragraph` at the computed position
   within the inner area. Apply `Style::bg(user_bg)` or `Style::bg(omen_bg)` to the block.
4. Fill the role header row with the styled label, then render message content below it.
5. Update `draw.rs` call site to pass `&ui_state.chat_history` instead of
   `&ui_state.chat_history_text`.
6. Scroll arithmetic: replace `rendered_line_count(flat_string)` with
   `sum(rendered_line_count(msg_content) + 2)` (header row + spacer).

LOC ratchet impact: `panes.rs` will grow; update the ratchet in
`src/app_core/guardrails_tests/module_sizes.rs` accordingly.

---

## Non-goals

- Bubble/speech-balloon style layouts (not compatible with the existing Ratatui terminal
  character grid paradigm without significant complexity).
- Per-message timestamps in the chat pane (useful, but deferred — layout complexity).
- Markdown rendering changes (the existing renderer is reused per-message; no changes needed).
- Changing the API role fields sent to the LLM (`user` / `assistant` remain unchanged; only
  the content is prefixed).

---

## Consequences

### Positive

- Immediately readable turn boundaries; much easier to navigate long conversations.
- OMEN identity is consistent across the full surface: UI, label, system prompt, session export.
- LLM-visible provenance labels prevent the "profile conflation" class of failure deterministically
  and without any heuristic logic.
- Steps 1 and 2 ship with near-zero risk; Step 3 is the only non-trivial change.

### Negative / risks

- Step 3 (per-message blocks) requires scroll arithmetic rewrite — high surface area for
  off-by-one errors. Must be validated against long conversations and edge cases
  (empty messages, tool-only assistant turns, very short terminal heights).
- LLM content labels (Step 2) add a small token overhead per turn (~6 tokens per message).
  Negligible at current context lengths; note for future tight-budget eval scenarios.
- Background color availability depends on the terminal. Terminals without true-color support
  will fall back to the nearest 256-color approximation; this must be tested.
