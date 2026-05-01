# The Shoggoth Incident — April 19, 2026

## Name

The incident is named after H.P. Lovecraft's shoggoths: shapeless, mindless entities that repeat
a single phrase endlessly — *"Tekeli-li! Tekeli-li!"* — as they consume everything in their path.
Gemma produced the functional equivalent: 1,454 repetitions of `_mountains_of_knowledge_!` across
a 22-minute, 44,550-character generation that ended with `finish_reason=stop`, as though nothing
had gone wrong.

The second incident, with Qwen3.6-35b-a3b, produced a silent variant: 34+ minutes of generation
with no chunks reaching the audit log and no stop — the shoggoth consuming tokens in the dark.

---

## Incident 1 — Gemma (April 18, 2026 ~22:41 UTC)

**Model:** `google/gemma-4-26b-a4b` (loaded during session; config still reported `google/gemma-4-e4b`)

**Session:** `642d774c-28ef-466f-a63e-705f81be8bd5` (never exported to a session log file)

**Audit range:** lines ~209,242 – 226,329 of `~/.config/omen/health/audit.jsonl`

### Timeline

| UTC | Event |
|-----|-------|
| ~22:19 | `write_file` rejected — selfmod gating active |
| ~22:19 | `search_replace` rejected — selfmod gating active |
| ~22:35 | `selfmod_plan` → `Error: Missing intent` |
| ~22:41 | Model begins recovery turn. Enters runaway loop. |
| ~23:03 | `finish_reason=stop` — runtime declares success. 1,454 reps of `_mountains_of_knowledge_!` emitted. |
| ~23:03 | User renames session "Mountains of knowledge!" |

### Reconstructed output

- Duration: ~22 minutes
- Length: 44,550 characters
- Dominant token sequence: `_mountains_of_knowledge_!`
- Repetition count: 1,454
- Stop reason: `stop` (not an error)
- Chunks: fully logged to audit.jsonl as individual `MessageChunk` events

### Proximate cause

`selfmod_plan` returned `Missing intent`. The model attempted a verbal recovery turn explaining
the missing intent and repairing the call. During that recovery it entered a repetitive generation
loop and never escaped.

### Contributing factors

1. Direct edit tools (`write_file`, `search_replace`) remained visible and callable under selfmod
   gating, requiring runtime rejection rather than schema-level exclusion. Multiple rejected
   attempts degraded context coherence before the fatal turn.
2. `selfmod_plan` schema accepted malformed calls silently enough to produce textual errors rather
   than structured repair hints. The model had no machine-usable next-action after `Missing intent`.
3. The streaming pipeline had no repetition breaker. 1,454 identical tokens triggered no
   interrupt, no event, no log entry beyond the chunks themselves.
4. Model attribution is ambiguous: inventory showed `google/gemma-4-26b-a4b` loaded during the
   incident window, but `ConfigChanged` still reported `llm.model = google/gemma-4-e4b`. No
   served-model field exists on `MessageChunk` or `MessageStop`.

---

## Incident 2 — Qwen3.6-35b-a3b (April 19, 2026 ~01:11 UTC)

**Model:** `qwen/qwen3.6-35b-a3b`

**Session:** `8adb4870-737a-4633-bd11-7328af005e6e`

### Timeline

| UTC | Event |
|-----|-------|
| ~01:02 | `selfmod_plan` → `Error: search text not found in file` |
| ~01:02 | Context hits 75% threshold. Summarizer calls `qwen/qwen3-32b`. |
| ~01:02 | **Fatal: Context summary generation failed** — `qwen/qwen3-32b` unloaded (400 Bad Request) |
| ~01:07 | `read_file(src/lib.rs)` → `No such file or directory` — model hallucinating paths |
| ~01:08 | `read_file(src/agent/tools/mod.rs)` → `No such file or directory` |
| ~01:11 | Three greenfield `read_file` tool calls. `PromptAssemblyCompleted`. New generation starts. |
| ~01:45 | No `MessageChunk` or `MessageStop` in audit log. 34+ minutes elapsed. |

### Why the summarizer used the wrong model

The user had been testing `qwen/qwen3-32b`, then switched to `qwen/qwen3.6-35b-a3b`. The
summarizer called `chat_complete_no_gate`, which reads `cfg.model` at call time. At the moment
the 75% threshold fired, the config had already been updated to `qwen3.6-35b-a3b`, but
`qwen3-32b` had already been unloaded. The config reflects the *target* model; the inventory
reflects what is *actually loaded*. These can diverge during a model switch, and the
summarizer had no fallback.

### What the Fatal error actually did

`build_paged_messages` propagated the summary error up to `agent_orchestrator`, which emitted
`DomainError::Fatal` and aborted the turn. The history eviction was also skipped — because the
drain happened *after* `update_context_summary`, which never returned. So the context stayed
full, the next turn immediately hit 75% again, and the same failure fired again. The model
received a broken context on every subsequent turn and entered a silent runaway.

The silent variant (no chunks in audit) is likely explained by the corrupted context state:
the model may have been receiving malformed prompt assemblies and producing output that was
dropped or never streamed back.

---

## Fix Applied

**File:** `src/agent/session/compaction.rs`

Both paths that called `update_context_summary` previously propagated errors via `?`:

- `pressure_compact_history` (line ~101): error propagated → history not drained → context
  never evicted → same Fatal on next turn
- `build_paged_messages` (line ~398): error mapped to `anyhow::anyhow!` → propagated as
  `DomainError::Fatal` → turn aborted

**Change:** Both now catch the error with `if let Err(e) = ...`, write a `[WARN][Compaction]`
line to `error.log`, and continue. History is evicted even without a summary. The LLM call
proceeds with compacted but unsummarized context.

This means a model switch mid-session no longer blocks generation. The session degrades
gracefully to unsummarized compaction until a stable model is confirmed.

---

## Open Issues

### Not fixed in this patch

1. **No repetition breaker in the streaming pipeline.** A normalized-token repetition counter
   with a configurable threshold (e.g. 20 consecutive identical tokens) should fire
   `GenerationAborted` and surface the event to the UI.

2. **Direct edit tools remain visible under selfmod gating.** `write_file` and `search_replace`
   should be removed from the tool schema when `config.selfmod.enabled` and gating is active,
   not merely rejected at runtime. Pre-call rejection wastes a turn and degrades context.

3. **`selfmod_plan` schema validation does not return structured repair instructions.** A
   `Missing intent` error should include a machine-usable template, not a text string the model
   must parse and act on freeform.

4. **No served-model field on generation lifecycle events.** `PromptAssemblyCompleted`,
   `MessageChunk`, `MessageStop`, and `AgentTurnComplete` do not record which model actually
   served the request. Model attribution during incidents requires reconstructing inventory
   state from heartbeat events, which is indirect and unreliable during model switches.

5. **Summarizer model is not configurable via the config TUI.** The summarizer always uses the
   primary `cfg.model`. If a lightweight dedicated summarizer is desired, there is no
   `context_pipeline.summarizer_model` field and no UI surface to set one.

---

## Recommendations (priority order)

1. Add a repetition-detection interrupt to the streaming path. Threshold: 20 identical
   normalized tokens. Emit `GenerationAborted { reason: "repetition_detected" }`.
2. Hide `write_file` / `search_replace` from the tool schema when selfmod gating is active.
3. Add `served_model: Option<String>` to `MessageStop` and `AgentTurnComplete` events,
   populated from the actual request payload.
4. Add structured repair output to `selfmod_plan` validation errors.
5. Consider a `context_pipeline.summarizer_model` config field that defaults to the primary
   model but can be pinned independently.
