## RouterIntent

**Syntax:**
```rs
pub enum RouterIntent {
    Docs,
    Indexing,
    EditPatch,
}
```

**Description:**
Defines the specific routing intent for tool operations within the application core router module. Each variant represents a distinct mode of operation or data handling flow.

**Example:**
```rs
let current_intent = RouterIntent::Docs;
match current_intent {
    RouterIntent::EditPatch => handle_edit(),
    _ => handle_default(),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterDecision](RouterDecision.md)
- [ToolRouter](ToolRouter.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [contains_any](contains_any.md)
- [decide](decide.md)
- [router_prompt_for_allowlist](router_prompt_for_allowlist.md)
- [router_detects_docs_intent](router_detects_docs_intent.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
