<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0011: Lambda.ai Cloud Provider Integration

- Status: Retained as optional fallback (2026-04-18) — cloud inference tested; local Gemma-4 performance is sufficient for primary use. Cloud not currently required; kept for future heavy eval runs or frontier-model testing.
- Owners: repo maintainers
- Related:
  - ADR 0005 (Phase 5 — Self-Modification Ergonomics)
  - ADR 0006 (ASI-EVOLVE Closed-Loop Eval + Analyzer)
  - ADR 0007 (Context Window Resilience)

## Context

OMEN currently requires a local LM Studio instance for all LLM inference. This creates friction for:

- Testing frontier models (70B+) without owning the GPU hardware
- Running OMEN eval sessions (ADR 0006) without a local inference server running
- Sharing OMEN with collaborators who lack local GPU infrastructure

Lambda.ai offers two complementary options:

1. **Inference API** — OpenAI-compatible cloud API (`https://api.lambda.ai/v1`). No local GPU; pay per token. Immediate access to frontier models.
2. **On-demand GPU rental** — H100 SXM instances ($3.99/GPU/hr) for self-hosted inference. Run any model via vLLM or llama.cpp, then point OMEN at `http://localhost:8000`.

### Architectural fit

`OpenAiCompatClient.base_url()` (`src/llm/openai_compat.rs:173`) already handles full URLs:

```rust
if host.contains("://") {
    return host; // returned as-is, port field ignored
}
```

Setting `host: "https://api.lambda.ai"` in `omen.yaml` already routes all `/v1/chat/completions`, `/v1/models`, and `/v1/embeddings` calls to Lambda's API. The only missing pieces are:

1. `api_key: Option<String>` in `LlmConfig` — no such field exists today
2. `Authorization: Bearer <key>` header — not wired into `reqwest::Client` construction
3. Graceful no-ops for `load_model` / `unload_model` — these call LM Studio-specific
   `/api/v1/models/load|unload` endpoints that do not exist on cloud providers

No new provider struct is required. No `Session` refactoring is needed.

## Decision

### Part A: Lambda.ai Inference API (config + client changes)

**Config** (`src/config.rs` — `LlmConfig`):

Add one field:

```rust
#[serde(default)]
pub api_key: Option<String>,
```

**Client** (`src/llm/openai_compat.rs` — `OpenAiCompatClient::new()`):

When `api_key` is `Some(key)`, build `reqwest::Client` with a default
`Authorization: Bearer <key>` header:

```rust
let mut builder = reqwest::Client::builder();
if let Some(key) = &config.api_key {
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(
        reqwest::header::AUTHORIZATION,
        format!("Bearer {}", key).parse().unwrap(),
    );
    builder = builder.default_headers(headers);
}
let client = builder.build().unwrap_or_default();
```

**`load_model` / `unload_model` no-ops:**

Cloud providers return 404 or 405 on these LM Studio-specific endpoints.
Add `|| status == 404 || status == 405` to the existing error bypass logic so
a warning is logged but the session is not aborted.

**Example `omen.yaml`:**

```yaml
llm:
  host: "https://api.lambda.ai"
  port: 443         # ignored when host contains ://
  model: "llama-3.3-70b-instruct-fp8"
  api_key: "your-lambda-api-key"
  context_length: 65536
  temperature: 0.2
  reasoning_mode: false
```

`api_key` is read from disk; ensure `omen.yaml` is chmod 0600.

### Part B: Recommended models via Lambda Inference API

Lambda's inference API is OpenAI-compatible. Model IDs as of 2026-04-11:

| Model ID | Context | $/M tokens | Best for |
|----------|---------|-----------|----------|
| `llama-3.3-70b-instruct-fp8` | 131k | $0.20 | **Primary** — agentic coding, SML sessions |
| `qwen2.5-coder-32b-instruct` | 32k | ~$0.10 | Coding-specialized; faster and cheaper |
| `deepseek-r1-671b` | 64k | ~$0.90 | Complex multi-step reasoning |
| `llama-3.1-405b-instruct` | 131k | $0.90 | Premium reasoning; high cost |
| `llama-3.2-11b-vision-instruct` | 128k | ~$0.04 | Multimodal / fast cheap tasks |

**Recommended for ADR 0006 eval harness**: `llama-3.3-70b-instruct-fp8` — best balance of capability, context length (131k covers long OMEN sessions), and cost ($0.20/M tokens).

**Token budget for a 1-hour eval session** (rough estimate at 100 tok/s throughput, assuming cloud latency):
- 1 hour ≈ 360k tokens input+output ≈ $0.07 at $0.20/M — negligible cost per session.

### Part C: H100 SXM self-hosted rental for 1-hour OMEN testing

Lambda on-demand instance: 80 GB VRAM · 208 vCPU · 1800 GiB RAM · 22 TiB SSD · **$3.99/GPU/hr**

Point OMEN at `http://localhost:8000` (vLLM) or `http://localhost:8080` (llama.cpp).

| Model | Precision | Est. VRAM | Fits 80 GB? | Est. tok/s | Notes |
|-------|-----------|-----------|-------------|-----------|-------|
| Llama 3.3 70B | FP8 | ~70 GB | Yes (tight) | 100–150 | ~10 GB headroom for KV cache; usable batch=1 |
| Qwen 34B | BF16 | ~68 GB | **Yes** | 200–300 | Comfortable fit; best throughput/capability tradeoff |
| Mistral 7B / Qwen 7B | BF16 | ~14 GB | Yes | 350–500 | More than needed; useful for throughput benchmarks |
| Llama 3.1 70B | BF16 | ~140 GB | **No** | — | Requires 2× H100 |
| DeepSeek R1 671B | AWQ 4-bit | ~350 GB | **No** | — | Requires 8× H100 minimum |

**Recommended for 1-hour H100 test**:
- `Qwen 34B BF16` — comfortable VRAM fit, ~200–300 tok/s, straightforward to load
- `Llama 3.3 70B FP8` — frontier quality, tight but workable; use vLLM with `--max-model-len 32768` to reduce KV cache pressure

Serving stack: vLLM (`pip install vllm && vllm serve <model-id>`) or llama.cpp server (`./llama-server -m model.gguf`). Lambda instances have CUDA pre-installed.

**Cost**: $3.99 flat for 1 hour regardless of actual inference volume.

### Part D: GPU rental alternatives

| Provider | GPU | On-demand | Spot / Community | Notes |
|----------|-----|-----------|-----------------|-------|
| **Lambda Labs** | H100 SXM 80 GB | $3.99/hr | None | Pre-configured CUDA/PyTorch; no preemption risk; immediate start |
| **vast.ai** | H100 SXM 80 GB | ~$2.10/hr | $1.50–$1.87/hr | Peer marketplace; filter verified hosts (≥90% uptime score) to minimize preemption |
| **RunPod** | H100 SXM 80 GB | $2.69/hr | $1.99/hr (Community) | More transparent reliability tiers than vast.ai; good middle ground |
| **RunPod** | H100 PCIe 80 GB | $1.39–$2.39/hr | Varies | Cheaper; PCIe memory bandwidth lower than SXM (~half NVLink bandwidth) |
| **CoreWeave** | H100 PCIe 80 GB | $4.76/hr | None | Enterprise-grade; CPU and RAM billed separately on top |
| **Paperspace** | H100 | $5.95/hr | None | Not recommended — premium pricing, no advantage for short sessions |

**Tradeoff summary for a 1-hour OMEN test session**:

| Priority | Choice | Cost |
|----------|--------|------|
| Zero friction, no preemption | Lambda Labs | $3.99 |
| Cheapest reliable option | vast.ai (verified host) | $1.87–$2.10 |
| Balance of cost + reliability | RunPod Community | $1.99 |

For a non-critical 1-hour test, vast.ai verified hosts are an acceptable gamble and save ~50%. For ADR 0006 eval runs where reproducibility matters, Lambda's on-demand is preferred.

## Non-goals

- Multi-provider routing (e.g. inference to Lambda, embeddings to local LM Studio) — future; requires `aux_hosts`-style provider tagging
- API key rotation or secrets management beyond file permissions — not in scope
- Streaming tool-call format differences between Lambda and LM Studio — evaluate empirically during first test session
- Automatic fallback to cloud when local LM Studio is unreachable — future

## Implementation notes (rolling)

*This section updated as implementation proceeds.*

- 2026-04-12: Implemented `llm.api_key` in `LlmConfig` and wired `Authorization: Bearer ...` into `OpenAiCompatClient`.
- 2026-04-12: Treated `/api/v1/models/load|unload` 404/405 as no-ops and skipped LM Studio-specific load verification when model management is unsupported.
- 2026-04-18: Cloud inference trial concluded. Local `google/gemma-4-e4b` via LM Studio (`192.168.2.60:1234`) is the primary model and is performing well — cloud is no longer needed for routine sessions. Lambda/vLLM cloud path remains available in config (`api_key`, Bearer header wiring) but is deprioritized to optional. Primary use cases going forward: frontier-model testing (70B+), long ADR 0006 eval runs requiring extended context, or experiments where local hardware is saturated by the verifier sidecar.

## Success criteria

- `omen.yaml` with `host: "https://api.lambda.ai"` and a valid `api_key` starts a working OMEN session
- `cargo test` passes with no regressions
- `load_model` / `unload_model` log a warning but do not abort the session when targeting a cloud provider
- A 1-hour eval session (ADR 0006 eval harness, once built) completes end-to-end against `llama-3.3-70b-instruct-fp8`
