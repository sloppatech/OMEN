## build_verifier_llm

**Syntax:**
```rs
fn build_verifier_llm(config: &Config, main_llm: &Arc<dyn LlmProvider>) -> Arc<dyn LlmProvider>
```

**Description:**
Initializes an LLM provider for verification tasks by either configuring a dedicated endpoint from the epistemic policy or defaulting to the primary LLM.

**Parameters:**
- `config` — The application configuration containing the epistemic policy and LLM settings.
- `main_llm` — A reference to the primary LLM provider used as a fallback if no verifier endpoint is defined.

**Returns:**
An atomic reference-counted pointer to an implementation of `LlmProvider`.

**Example:**
```rs
let verifier_llm = build_verifier_llm(&config, &main_llm);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [reprompt_after_verifier_rejection](reprompt_after_verifier_rejection.md)
- [apply_epistemic_verifier](apply_epistemic_verifier.md)
- [maybe_run_verifier](maybe_run_verifier.md)
<!-- OMEN:SEE_ALSO:END -->
