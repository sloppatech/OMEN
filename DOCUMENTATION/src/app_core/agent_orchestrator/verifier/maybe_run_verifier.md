## maybe_run_verifier

**Syntax:**
```rs
async fn maybe_run_verifier(
    final_text: String,
    drift_outcome: &Option<PolicyOutcome>,
    drift_triggers: &[crate::app_core::epistemic_policy::TriggerReason],
    llm: &Arc<dyn LlmProvider>,
    session: &Arc<TokioMutex<Session>>,
    config: &Config,
    event_bus: &Arc<EventBus>,
    session_id: &str,
) -> String
```

**Description:**
Conditionally executes an epistemic verification process on the provided text if high-risk drift is detected. If the verifier rejects the content, it attempts to generate a corrected version via reprompting.

**Parameters:**
- `final_text` — The candidate text string to be verified.
- `drift_outcome` — An optional outcome from a policy check; verification only proceeds if this indicates high risk.
- `drift_triggers` — A collection of reasons that triggered the drift detection.
- `llm` — The LLM provider used for both the verification logic and potential reprompting.
- `session` — A thread-safe reference to the current active session state.
- `config` — Application configuration containing the `high_risk_verifier` toggle.
- `event_bus` — The system event bus used to publish verification lifecycle events.
- `session_id` — The unique identifier for the current session context.

**Returns:**
A `String` containing the reprompted text if a rejection occurred and recovery was successful; otherwise, returns the original `final_text`.

**Example:**
```rs
let processed_text = maybe_run_verifier(
    original_content,
    &Some(high_risk_outcome),
    &triggers,
    &llm_provider,
    &session_handle,
    &app_config,
    &bus,
    "sess_01H2"
).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_verifier_llm](build_verifier_llm.md)
- [reprompt_after_verifier_rejection](reprompt_after_verifier_rejection.md)
- [apply_epistemic_verifier](apply_epistemic_verifier.md)
<!-- OMEN:SEE_ALSO:END -->
