<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0023: Model Load Profiles

- Status: Implemented (2026-04-19) — `llm.load_profiles` resolves per-model load settings for LM Studio model loads.
- Owners: repo maintainers
- Related:
  - ADR 0007 (Context Window Resilience)
  - ADR 0011 (Lambda AI Cloud Provider)
  - ADR 0021 (Secondary-GPU Verifier Sidecar and Non-LMStudio Runtime)

---

## Context

OMEN previously loaded LM Studio models with a single global load configuration:

- `llm.context_length`
- `llm.kv_cache_offload`

That is insufficient because different local models have materially different load constraints.
A small model can safely use a large context and GPU KV cache offload, while a larger or MoE
model may require a smaller context, CPU KV cache, Flash Attention, a particular eval batch
size, or a specific expert count.

The operator should not have to manually edit global LLM settings every time they switch models.
The correct behavior is:

1. Define a model load profile once.
2. Match that profile automatically when a model is selected or loaded.
3. Send the matched load parameters to LM Studio's `/api/v1/models/load` endpoint.
4. Keep existing global settings as the fallback for models without profiles.

This is specifically a model-management decision for LM Studio-style backends. vLLM and hosted
OpenAI-compatible providers do not expose OMEN-managed load/unload semantics and should continue
to be treated as already-serving endpoints.

---

## Decision

OMEN will support per-model load profiles under `llm.load_profiles`.

The first matching profile wins. Matching is case-insensitive and supports simple `*` wildcard
patterns. If a profile has no `model_patterns`, its `name` is treated as a match pattern.

Supported profile fields:

| Field | Meaning |
|---|---|
| `name` | Human-readable profile name; also a fallback match pattern when no explicit patterns are present. |
| `model_patterns` | Model IDs or wildcard patterns this profile applies to. |
| `models` / `model_ids` / `matches` | YAML aliases for `model_patterns`. |
| `context_length` | LM Studio load-time context length. |
| `kv_cache_offload` | Config-friendly name for LM Studio's `offload_kv_cache_to_gpu`. |
| `offload_kv_cache_to_gpu` | Alias for `kv_cache_offload`. |
| `eval_batch_size` | Optional LM Studio llama.cpp eval batch size. |
| `flash_attention` | Optional LM Studio Flash Attention setting. |
| `num_experts` | Optional MoE expert count. |

Example:

```yaml
llm:
  model: qwen2.5-7b-instruct
  host: localhost
  port: 1234
  provider: lmstudio
  context_length: 4096
  kv_cache_offload: true

  load_profiles:
    - name: qwen-coder-large
      model_patterns:
        - "*qwen3-coder*"
      context_length: 32768
      kv_cache_offload: false
      eval_batch_size: 1024
      flash_attention: true
      num_experts: 8

    - name: small-local
      models:
        - "*7b*"
      context_length: 8192
      offload_kv_cache_to_gpu: true
```

---

## Design

### Config schema

`LlmConfig` gains:

```rust
pub load_profiles: Vec<LlmLoadProfile>
```

`LlmLoadProfile` contains optional load fields. Omitted fields inherit from the base LLM config
where a base value exists (`context_length`, `kv_cache_offload`) or are omitted from the LM Studio
request where no base value exists (`eval_batch_size`, `flash_attention`, `num_experts`).

Validation rejects:

- profile entries with neither `name` nor `model_patterns`,
- `context_length < 512`,
- `eval_batch_size == 0`,
- `num_experts == 0`.

### Resolution

`LlmConfig::resolve_load_profile(model_id)` returns an `LlmResolvedLoadConfig`.

Resolution order:

1. Start from global fallback values:
   - `llm.context_length`
   - `llm.kv_cache_offload`
2. Find the first matching profile.
3. Overlay any fields set by that profile.
4. Return the resolved load config.

`LlmConfig::apply_load_profile_for_model(model_id)` also updates the runtime `LlmConfig`
`context_length` and `kv_cache_offload` fields so the rest of OMEN's context accounting remains
aligned with the loaded model.

### Load request

LM Studio load requests now include the resolved profile values:

```json
{
  "model": "qwen/qwen3-coder",
  "context_length": 32768,
  "offload_kv_cache_to_gpu": false,
  "eval_batch_size": 1024,
  "flash_attention": true,
  "num_experts": 8
}
```

Optional fields are omitted when the resolved profile does not set them.

### UI/model switching behavior

When the operator selects a model in the TUI:

1. OMEN applies the matching load profile to the app config and active session client.
2. OMEN persists the updated config.
3. OMEN sends `AgentCommand::LoadModel { context_length: None }`.
4. The LLM client resolves the profile at load time and sends the final LM Studio load request.

This removes the prior behavior where the app captured the old global context length and passed
it as an explicit load override, which prevented profile-specific context lengths from taking
effect.

Already-loaded model activation also applies the profile locally so context accounting and future
load attempts use the selected model's profile.

---

## Consequences

### Benefits

- Operators can keep one stable config with multiple model-specific load profiles.
- Large, small, embedding-adjacent, and MoE models can coexist without manual setting churn.
- KV cache behavior is now actually sent to LM Studio during load rather than only existing in
  OMEN config.
- Existing configs continue to work because `load_profiles` defaults to an empty list.
- Non-LMStudio runtimes remain protected by existing provider semantics and do not receive
  LM Studio model-management requests.

### Tradeoffs

- The first matching profile wins, so profile order matters.
- Pattern matching is intentionally simple. It supports exact, substring-normalized, and `*`
  wildcard matching, not full regular expressions.
- Applying a profile updates the persisted `llm.context_length` and `llm.kv_cache_offload`
  fallback fields. This is deliberate so context accounting follows the selected model, but it
  means the global fallback reflects the last profile-applied model after saving.

### Follow-up

- Surface matched profile name and resolved load parameters in the config/model UI.
- Consider a dedicated profile editor if load profiles become common enough to manage in-app.
- Add an integration test with a local HTTP test server if LM Studio load semantics continue to
  expand.

