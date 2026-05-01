## apply_epistemic_verifier

**Syntax:**
```rs
pub(super) async fn apply_epistemic_verifier(
    final_text: String,
    llm: &Arc<dyn LlmProvider>,
    session: &Arc<TokioMutex<Session>>,
    config: &Config,
    event_bus: &Arc<EventBus>,
    session_id: &str,
) -> String
```

**Description:**
Evaluates the provided text for epistemic drift and executes a secondary verification pass if risk is detected. It publishes an `EpistemicRiskDetected` event to the event bus when the session state indicates potential drift.

**Parameters:**
- `final_text` — The input string content to be analyzed and verified.
- `llm` — An asynchronous provider for LLM operations used during verification.
- `session` — A thread-safe reference to the current session containing classification logic and state.
- `config` — System configuration settings required for the verification process.
- `event_bus` — The bus used to broadcast domain events related to detected risks.
- `session_id` — The unique identifier for the active session.

**Returns:**
The resulting string after the epistemic verification process has been applied.

**Example:**
```rs
let verified_text = apply_epistemic_verifier(
    draft_content,
    &llm_provider,
    &session_handle,
    &app_config,
    &bus,
    "sess_01H2..."
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [maybe_run_verifier](maybe_run_verifier.md)
- [build_verifier_llm](build_verifier_llm.md)
- [reprompt_after_verifier_rejection](reprompt_after_verifier_rejection.md)
<!-- OMEN:SEE_ALSO:END -->
