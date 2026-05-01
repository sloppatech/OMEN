## verify

**Syntax:**
```rs
async fn verify(&self, draft: &str, outcome: &PolicyOutcome, triggers: &[TriggerReason]) -> Result<VerifierVerdict, DomainError>
```

**Description:**
Asynchronously sends a request to an underlying Language Model (LLM) to determine if a provided draft response adheres to a specified policy outcome and set of trigger reasons. It returns a structured verdict based on the LLM's analysis.

**Parameters:**
- `draft` — The text content of the response that needs verification.
- `outcome` — The specific policy compliance state required for the draft (e.g., SUCCESS, CHALLENGE).
- `triggers` — A slice of reasons detailing why this verification is being run, which guides the LLM's context.

**Returns:**
A `Result` containing a `VerifierVerdict` if successful, or a `DomainError` if the verification process fails.

**Example:**
```rs
let draft_text = "The policy was followed correctly.";
let outcome = PolicyOutcome::Compliance;
let triggers: Vec<TriggerReason> = vec![TriggerReason::Safety];

// Assuming 'self' is an instance of the verifier agent
match self.verify(draft_text, &outcome, &triggers).await {
    Ok(verdict) => println!("Verification successful: {:?}", verdict),
    Err(e) => eprintln!("Verification failed: {}", e),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierVerdict](VerifierVerdict.md)
- [label](label.md)
- [parse_verdict](parse_verdict.md)
- [is_rejection](is_rejection.md)
- [EpistemicVerifier](EpistemicVerifier.md)
- [new](new.md)
- [parse_approve](parse_approve.md)
- [parse_reject_challenge](parse_reject_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
