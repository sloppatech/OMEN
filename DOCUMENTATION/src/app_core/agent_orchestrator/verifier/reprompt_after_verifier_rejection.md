## reprompt_after_verifier_rejection

**Syntax:**
```rs
async fn reprompt_after_verifier_rejection(
    session: &Arc<TokioMutex<Session>>,
    llm: &Arc<dyn LlmProvider>,
    verdict: &VerifierVerdict,
) -> Option<String>
```

**Description:**
Generates a new LLM response by injecting corrective system directives into the session history based on a verifier's rejection verdict.

**Parameters:**
- `session` — A thread-safe reference to the active conversation session containing message history.
- `llm` — The LLM provider used to process the updated message list.
- `verdict` — The verification result determining if the prompt requires a challenge or external resource recommendation.

**Returns:**
An `Option<String>` containing the cleaned LLM response content, or `None` if the verdict is an approval, the session cannot be accessed, or the LLM call fails.

**Example:**
```rs
let verdict = VerifierVerdict::RejectRequireExternalization { 
    paths: vec!["https://example.org".to_string()] 
};

if let Some(new_response) = reprompt_after_verifier_rejection(&session, &llm, &verdict).await {
    // Proceed with the corrected response
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_verifier_llm](build_verifier_llm.md)
- [apply_epistemic_verifier](apply_epistemic_verifier.md)
- [maybe_run_verifier](maybe_run_verifier.md)
<!-- OMEN:SEE_ALSO:END -->
