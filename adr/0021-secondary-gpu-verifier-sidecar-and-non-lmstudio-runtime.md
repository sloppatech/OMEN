<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0021: Secondary-GPU Verifier Sidecar and Non-LMStudio Runtime

- Status: Implemented in practice (2026-04-18) — VM-local `llama.cpp` verifier sidecar is live on the RTX3060 and serving high-risk verifier turns
- Owners: repo maintainers
- Related:
  - ADR 0001 (Archon Sovereign Core)
  - ADR 0002 (Guardrails and ToolRegistry Decomposition)
  - ADR 0006 (OMEN Improves OMEN: Eval + Analyzer + Cognition Base)
  - ADR 0012 (Eval Harness, Analyzer, and Variant Search)
  - ADR 0013 (Multi-Agent Workflows)
  - ADR 0019 (Sycophancy Guard and Epistemic Policy)
- External references:
  - `https://github.com/ggml-org/llama.cpp`
  - `https://github.com/vllm-project/vllm`
  - `https://github.com/aphrodite-engine/aphrodite-engine`
  - `https://github.com/sgl-project/sglang`
  - `https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507`
  - `https://huggingface.co/ggml-org/gemma-3-4b-it-GGUF`

## Implementation status update (2026-04-18)

Implemented in practice:

- OMEN now supports a verifier-specific endpoint/config surface and sidecar lifecycle management.
- The verifier runs as a VM-local `llama-server` sidecar with OpenAI-compatible HTTP semantics.
- High-risk ADR 0019 verifier checks are routed through that sidecar and are visible in audit/debug output via sidecar lifecycle, output, check-start, verdict, and completion events.
- Managed-sidecar startup and request handling have been confirmed end-to-end in live audit logs.

Still intentionally deferred:

- formal eval gating for verifier quality / false-positive rate / latency budget
- model/runtime tuning and possible promotion to the documented `vLLM` + Qwen upgrade path

Those remaining items now belong to the deferred eval/analyzer track in ADR 0006 and ADR 0012 rather than core verifier plumbing.

---

## Context

ADR 0019 Phase 3 depends on a verifier/compliance model that is operationally separate from the
main agent model.

That path was previously blocked by hardware topology:

- the main host GPU workload already lives on the RTX3090,
- the 3090 host is not to be disturbed for verifier experiments,
- and the VM did not previously have its own usable verifier-grade GPU.

As of 2026-04-17, that blocker is removed:

- the main host remains on the RTX3090,
- this VM now has access to an RTX3060 12GB,
- and the verifier can therefore be deployed as a separate local service without touching the
  host runtime.

This creates a different deployment profile from the main host:

- the verifier is a bounded, single-purpose sidecar,
- it does not need UI-first model management,
- it does not need LM Studio's host-centric workflow,
- and it only needs an OpenAI-compatible HTTP endpoint plus predictable memory behavior.

This matters because OMEN already has the right client abstraction for non-LMStudio backends:

- `OpenAiCompatClient` can talk to standard `/v1/*` endpoints,
- `LlmProviderType::Vllm` and `LlmProviderType::Hosted` already represent "OpenAI-compatible,
  no load/unload API" semantics,
- the verifier path from ADR 0019 should therefore reuse that surface instead of inventing a
  second integration pattern.

The design problem is now:

> Which verifier runtime and model should OMEN use on the VM-local RTX3060 12GB so Phase 3 of
> ADR 0019 can proceed without modifying the main RTX3090 host deployment?

---

## Decision

OMEN should run the ADR 0019 verifier as a **VM-local OpenAI-compatible sidecar** on the
RTX3060 12GB and should **not use LM Studio for that path**.

### 1. Separate the verifier runtime from the main host runtime

The RTX3090 host remains the main-agent environment and is out of scope for this ADR.

The verifier becomes:

- a separate local process,
- bound to the VM's RTX3060,
- independently restartable,
- and reachable over localhost via an OpenAI-compatible API.

This preserves host stability while unblocking ADR 0019 Phase 3.

### 2. Default verifier engine: `llama.cpp` (`llama-server`)

The default verifier runtime for this VM should be:

- `llama.cpp` as the engine,
- `llama-server` as the sidecar process,
- OMEN integration via existing OpenAI-compatible client code using `provider: hosted`.

Rationale:

1. It is the best fit for a single-GPU, single-purpose verifier sidecar.
2. It exposes an OpenAI-compatible HTTP server directly.
3. It supports NVIDIA CUDA.
4. It supports aggressive quantization and CPU+GPU hybrid fallback.
5. It avoids LM Studio entirely.
6. It is operationally lighter than vLLM/SGLang-class serving stacks for a verifier that does
   not need cluster-grade throughput.

This ADR does **not** reject vLLM/SGLang as technologies. It rejects them as the **default**
for this particular verifier-sidecar role.

### 3. Default verifier model: `ggml-org/gemma-3-4b-it-GGUF` at `Q8_0`

The initial verifier model should be:

- model family: Gemma 3 4B IT,
- distribution: `ggml-org/gemma-3-4b-it-GGUF`,
- quantization target: `Q8_0`,
- engine: `llama-server`.

Reasoning:

- the GGUF build is already published for `llama.cpp`,
- the official repository lists a `Q8_0` artifact at roughly 4.13 GB and a `Q4_K_M` artifact
  at roughly 2.49 GB,
- both fit comfortably inside a 12 GB RTX3060,
- and `Q8_0` leaves materially more quality headroom than the smallest 4-bit option while still
  staying well within the VRAM budget.

For verifier duties, the runtime should cap context length conservatively at first
(`4096` or `8192`, not the model maximum) because the verifier prompt is short and bounded.

### 4. First upgrade path if verifier quality is insufficient: `vLLM` + `Qwen/Qwen3-4B-Instruct-2507`

If Gemma 3 4B Q8 underperforms on verifier-specific evals, the first upgrade path should be:

- engine: `vLLM`,
- model: `Qwen/Qwen3-4B-Instruct-2507`,
- endpoint style: standard OpenAI-compatible server,
- config semantics: `provider: vllm`.

Reasoning:

- the Qwen model card explicitly documents deployment with `vllm>=0.8.5` and
  `sglang>=0.4.6.post1`,
- the model is 4B parameters and therefore plausibly fits on a 12 GB card when used with a
  deliberately reduced verifier context,
- and the current codebase already has explicit `vllm` provider semantics.

This is the **upgrade path**, not the default path, because it is heavier operationally than
`llama.cpp` for the verifier use case.

### 5. `LM Studio` is explicitly rejected for the VM-side verifier

LM Studio remains acceptable for host-side or UI-first workflows elsewhere, but it is not the
right default for this VM-local verifier because:

- the verifier is not a GUI-managed primary chat runtime,
- the verifier does not need model load/unload UX,
- OMEN already supports generic OpenAI-compatible backends,
- and the VM now has a real local GPU, so the verifier can be served directly.

---

## Evaluated alternatives

### `Aphrodite Engine`

Interesting aspects:

- OpenAI-compatible server,
- broad quantization support,
- `--single-user-mode` specifically intended to reduce memory usage when not serving at scale,
- support for semi-modern GPUs down to Pascal-class cards.

Why not the default:

- it introduces a second specialized serving stack when the current repo already has
  straightforward `hosted` / `vllm` semantics,
- its AGPL-3.0 license is a stronger operational constraint than `llama.cpp` or `vLLM`,
- and the verifier sidecar does not need most of Aphrodite's multi-user / scale-oriented surface.

Conclusion:

- **Keep as a strong experimental alternative**, especially if `llama.cpp` quality is adequate
  but we want richer quantization controls.

### `SGLang`

Interesting aspects:

- strong OpenAI-API compatibility,
- extensive quantization support,
- optimized from single GPU to large distributed clusters,
- directly recommended by the Qwen 3 model card.

Why not the default:

- it is excellent infrastructure, but the verifier is a bounded sidecar, not a throughput-max
  serving cluster,
- and it is operationally larger than needed for the first verifier deployment.

Conclusion:

- **Acceptable upgrade path**, especially for HF-native Qwen serving if vLLM is not satisfactory.

### `vLLM`

Why not the default:

- best codebase fit for HF-native models,
- but heavier than necessary for the first single-user verifier sidecar,
- and does not buy enough over `llama.cpp` when the chosen first model is already available in
  ready-to-run GGUF form.

Conclusion:

- **Preferred HF-native upgrade path**, not the first deployed runtime.

### Stay on `LM Studio`

Rejected.

It is the wrong operational shape for this VM-local secondary-GPU verifier role.

---

## Consequences

### Positive

- ADR 0019 Phase 3 is unblocked by architecture, not just by hardware.
- The RTX3090 host remains untouched.
- The verifier becomes independently deployable and restartable.
- The codebase can reuse its existing OpenAI-compatible client path.
- The first chosen runtime is lightweight and well within the RTX3060 12 GB budget.
- Future engine swaps remain possible because the contract is HTTP/OpenAI-compat, not a
  vendor-specific GUI.

### Negative / risks

- `llama.cpp` is the most pragmatic runtime here, not necessarily the absolute best quality-per-token
  runtime for every 4B model.
- GGUF quantization may slightly reduce verifier quality versus full HF weights.
- If verifier prompts later require longer contexts or more complex structured output behavior,
  `vLLM` or `SGLang` may become more attractive.
- A second local runtime means another process to monitor and restart.

---

## Implementation note

This ADR selects the runtime path; it does not itself implement ADR 0019 Phase 3.

The follow-on implementation should:

1. Add a verifier-specific endpoint/config surface rather than reusing the main chat model slot.
2. Treat the verifier endpoint as `hosted`/OpenAI-compatible from OMEN's perspective.
3. Launch `llama-server` on the VM-local RTX3060 with `ggml-org/gemma-3-4b-it-GGUF:Q8_0`.
4. Start with `--ctx-size 4096` or `8192` and small concurrency (`-np 1` or equivalent).
5. Wire ADR 0019's `EpistemicVerifier` to this endpoint only for high-risk turns.
6. Gate the choice with evals:
   - contradiction-check quality,
   - false-positive rate,
   - latency budget,
   - and audit-trace completeness.
7. Only if evals show insufficient verifier quality, promote the upgrade path:
   `vLLM` + `Qwen/Qwen3-4B-Instruct-2507`.

---

## Operational sketch

Illustrative first deployment:

```bash
llama-server \
  -hf ggml-org/gemma-3-4b-it-GGUF:Q8_0 \
  --host 127.0.0.1 \
  --port 8081 \
  -c 8192
```

Illustrative OMEN-side intent:

```yaml
epistemic_policy:
  high_risk_verifier: true
  verifier_model: gemma-3-4b-it-q8

llm:
  provider: hosted
  host: 127.0.0.1
  port: 8081
```

The exact config shape may evolve, but the architectural contract should not:

- verifier is separate,
- verifier is VM-local,
- verifier is OpenAI-compatible,
- host RTX3090 path is unchanged,
- LM Studio is not used for this VM-side verifier.
