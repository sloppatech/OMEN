# Code Review: Lambda.ai Cloud Provider Integration (ADR 0011)

Covers: `src/config.rs`, `src/llm/openai_compat.rs`, `src/llm/openai_compat/types.rs`, `src/app_core/bus_commands.rs`  
ADR: `adr/0011-lambda-ai-cloud-provider.md`  
Reviewed by: Claude Code  
Status: **Resolved (2026-04-12)**

---

## Summary

The core implementation is correct and better than the ADR spec in several places. The Bearer
header wiring, `RedactedString` type, and `model_management_supported` flag are all well done.
Three issues require attention: one high-severity bug that breaks `unload_model` and model list
refresh for cloud providers, one medium-severity security issue where the API key leaks into eval
artifacts, and one low-severity architectural fragility in how the model-management bypass is
detected.

---

## What Is Solid

### `RedactedString`

Better than the ADR's `Option<String>`. The custom `Debug` impl (`<redacted>`) prevents the key
from appearing in tracebacks, panic messages, or structured logs. `serde(transparent)` means
`omen.yaml` round-trips the raw value correctly. Worth keeping; see Issue 2 for the one gap.

### Bearer header wiring (`openai_compat.rs:62–83`)

Cleaner than the ADR example:
- `.map(|k| k.0.trim()).filter(|k| !k.is_empty())` — blank keys produce no header, no silent empty
  `Authorization: Bearer ` sent to remote servers.
- `HeaderValue::from_str(&value)` with a graceful fallback on error — no `.unwrap()` that could
  panic on a key with non-ASCII bytes. The ADR's example had `.parse().unwrap()`.

### `model_management_supported: Arc<AtomicBool>` (`openai_compat.rs:45, 89, 97–103`)

Thread-safe flag that records the first 404/405 observation and persists it within the session.
All four relevant call sites check it: `load_model`, `load_model_with_context`, `unload_instance`,
and the `unload_model` legacy fallback. Once tripped, subsequent calls to those paths short-circuit
without another network round-trip.

### `bus_commands.rs` integration (`bus_commands.rs:357–430`)

The post-load inventory verification (which confirms the model actually loaded by querying LM
Studio's instance list) is correctly skipped when `supports_model_management()` returns false.
Both load and unload emit descriptive `NoticeIssued` events to the UI so the user sees why the
normal flow was bypassed.

---

## Issue 1 — High: `list_models_full()` hard-errors on 404 instead of falling through

`list_models_full()` (`openai_compat.rs:182–214`) tries `/api/v1/models` first (LM Studio-specific),
then falls back to `/v1/models` (OpenAI-compatible). The fallback fires only when `send()`
returns a **network-level error** — if the server responds with HTTP 404, `send()` succeeds and
the function returns `Err` at lines 188–193:

```rust
if let Ok(res) = self.client.get(&url).send().await {
    let status = res.status();
    if !status.is_success() {
        return Err(anyhow::anyhow!(
            "LM Studio /api/v1/models failed: {} {}",
            status, text
        ));
        // Lambda gets here on 404 — the /v1/models fallback is never reached
    }
    ...
}
// Falls through to /v1/models ONLY on network-level error, not HTTP 404/405
let url = format!("{}/v1/models", self.base_url());
```

**Impact:** `unload_model` calls `list_models_full().context(...)?.` at line 302. For Lambda,
this propagates a fatal `DomainError` **before** reaching the 404-bypass at lines 322–324. The
`bus_commands.rs` notice-and-continue path at lines 424–429 is never reached. Same failure for
`list_model_inventory` (used by `RefreshModels`). Any Lambda session that unloads a model or
refreshes the model list will return a fatal error.

**Fix** (`openai_compat.rs:188–193`):

```rust
if !status.is_success() {
    if !Self::is_model_management_unsupported_status(status) {
        return Err(anyhow::anyhow!(
            "LM Studio /api/v1/models failed: {} {}",
            status, text
        ));
    }
    // 404/405 from LM Studio-specific endpoint: fall through to /v1/models below
}
```

---

## Issue 2 — Medium: `RedactedString` serializes the raw key into eval artifacts

`RedactedString` correctly implements `Debug` as `<redacted>`. However `Serialize` is
delegated transparently to the inner `String` via `serde(transparent)`. `run_eval()` in
`evals/mod.rs:249` does:

```rust
let config_snapshot = match serde_yaml::to_string(config) { ... };
```

This writes the plaintext API key into `config_snapshot` inside every
`.omen/evals/<eval-id>/<run-id>/result.json`. Anyone with read access to the evals directory
(CI pipelines, shared repositories, human collaborators reviewing eval results) can extract the
key from the artifact.

**Fix** (`evals/mod.rs`, in `run_eval()`): zero the key before serializing the snapshot:

```rust
let mut snap_config = config.clone();
snap_config.llm.api_key = None;
let config_snapshot = match serde_yaml::to_string(&snap_config) {
    Ok(s) if !s.trim().is_empty() => s,
    Ok(_) => "(config snapshot empty)".to_string(),
    Err(e) => format!("(config snapshot serialization failed: {})", e),
};
```

---

## Issue 3 — Low: `supports_model_management()` requires a brittle downcast

`bus_commands.rs:358–361` and `424–427` both detect cloud-provider mode with:

```rust
(self.llm.as_ref() as &dyn std::any::Any)
    .downcast_ref::<crate::llm::openai_compat::OpenAiCompatClient>()
    .is_some_and(|c| !c.supports_model_management())
```

This works today because `OpenAiCompatClient` is the only provider. It is fragile in two ways:
1. A second `LlmProvider` implementor won't get the bypass — the downcast fails silently and
   `.is_some_and()` returns `false`, so it will go through the full verification path regardless.
2. The bypass logic is split between the provider (which sets the flag) and the command bus
   (which reads it via downcast), coupling the two unnecessarily.

**Fix**: add `supports_model_management()` as a default method on `LlmProvider`:

```rust
// app_core/interfaces.rs (or wherever LlmProvider is defined)
fn supports_model_management(&self) -> bool {
    true  // default: assume LM Studio-compatible
}
```

Override it in `OpenAiCompatClient`:

```rust
fn supports_model_management(&self) -> bool {
    self.model_management_supported.load(Ordering::Relaxed)
}
```

Then `bus_commands.rs` calls `self.llm.supports_model_management()` directly, no downcast.

---

## Action Items

| # | File | Issue | Priority | Status |
|---|------|-------|----------|--------|
| 1 | `src/llm/openai_compat.rs` | `list_models_full()` falls through to `/v1/models` on 404/405 from `/api/v1/models` | High | Closed |
| 2 | `src/evals/mod.rs` | Eval `config_snapshot` redacts `llm.api_key` before serialization | Medium | Closed |
| 3 | `src/app_core/interfaces.rs` | `supports_model_management()` promoted to `LlmProvider` trait; no downcasts in command bus | Low | Closed |
