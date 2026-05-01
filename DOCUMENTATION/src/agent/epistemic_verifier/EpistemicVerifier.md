## EpistemicVerifier

**Syntax:**
```rs
pub struct EpistemicVerifier { llm: Arc<dyn LlmProvider> }
```

**Description:**
A utility structure designed to verify the epistemic soundness of generated content by utilizing an underlying Language Model Provider (LLM). It encapsulates the necessary dependencies for running verification checks.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierVerdict](VerifierVerdict.md)
- [is_rejection](is_rejection.md)
- [label](label.md)
- [new](new.md)
- [verify](verify.md)
- [parse_verdict](parse_verdict.md)
- [parse_approve](parse_approve.md)
- [parse_reject_challenge](parse_reject_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
