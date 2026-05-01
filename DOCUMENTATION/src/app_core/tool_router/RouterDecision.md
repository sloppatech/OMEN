## RouterDecision

**Syntax:**
```rs
pub struct RouterDecision {
    pub intent: RouterIntent,
    pub allowlist: HashSet<String>,
}
```

**Description:**
Represents the result of a routing operation, containing the target intent and an allowlist of permitted identifiers.

**Example:**
```rs
let decision = RouterDecision {
    intent: RouterIntent::Home,
    allowlist: HashSet::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterIntent](RouterIntent.md)
- [ToolRouter](ToolRouter.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [contains_any](contains_any.md)
- [decide](decide.md)
- [router_prompt_for_allowlist](router_prompt_for_allowlist.md)
- [router_detects_docs_intent](router_detects_docs_intent.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
