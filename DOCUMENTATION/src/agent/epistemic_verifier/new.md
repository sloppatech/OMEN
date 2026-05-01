## new

**Syntax:**
```rs
pub fn new(llm: Arc<dyn LlmProvider>) -> Self
```

**Description:**
Initializes a new instance of the struct, requiring an active LLM provider for its operation.

**Parameters:**
- `llm` — An atomically reference counted pointer to any object implementing the `LlmProvider` trait.

**Returns:**
A newly constructed instance of the surrounding structure.

**Example:**
```rs
use std::sync::Arc;
// Assume LlmProvider is implemented by SomeConcreteLLM
let llm_provider: Arc<dyn LlmProvider> = Arc::new(SomeConcreteLLM::new());
let verifier = EpistemicVerifier::new(llm_provider);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [VerifierVerdict](VerifierVerdict.md)
- [is_rejection](is_rejection.md)
- [label](label.md)
- [EpistemicVerifier](EpistemicVerifier.md)
- [verify](verify.md)
- [parse_verdict](parse_verdict.md)
- [parse_approve](parse_approve.md)
- [parse_reject_challenge](parse_reject_challenge.md)
<!-- OMEN:SEE_ALSO:END -->
