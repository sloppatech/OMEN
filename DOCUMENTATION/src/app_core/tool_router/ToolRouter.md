## ToolRouter

**Syntax:**
```rs
pub trait ToolRouter {
    fn decide(query: &str) -> Option<RouterDecision>;
}
```

**Description:**
Defines the interface for routing logic used to select tools or actions based on input queries.

**Parameters:**
- `query` — The input string analyzed to determine the appropriate routing decision.

**Returns:**
A `Some(RouterDecision)` if a valid route is found, otherwise `None`.

**Example:**
```rs
// Usage with an implementation
let decision = ToolRouter::decide("open settings");
match decision {
    Some(dec) => handle(dec),
    None => fallback(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterDecision](RouterDecision.md)
- [decide](decide.md)
- [RouterIntent](RouterIntent.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [contains_any](contains_any.md)
- [router_prompt_for_allowlist](router_prompt_for_allowlist.md)
- [router_detects_docs_intent](router_detects_docs_intent.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
