## decide

**Syntax:**
```rs
fn decide(query: &str) -> Option<RouterDecision>
```

**Description:**
Analyzes a user query to determine the intended action scope and returns an `Option<RouterDecision>` containing a specific intent (Docs, Indexing, or EditPatch) along with a restricted tool allowlist. If no explicit intent is detected, it returns `None` to preserve full tool availability.

**Parameters:**
- `query` — The raw user input string to be analyzed for keyword matching.

**Returns:**
An `Option<RouterDecision>`:
- `Some(RouterDecision)` if the query matches a specific policy category (Docs, Indexing, or EditPatch), providing an intent type and a list of allowed tool names.
- `None` if no keywords match, indicating that standard routing rules should apply without restriction.

**Example:**
```rs
// Matches "docs" -> Returns RouterDecision with Docs intent
let result = decide("How do I use the RTL?");
assert!(result.is_some());
assert_eq!(result.unwrap().intent, RouterIntent::Docs);

// No match -> Returns None to allow all tools
let result = decide("I'm not sure what to ask yet.");
assert!(result.is_none());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterIntent](RouterIntent.md)
- [RouterDecision](RouterDecision.md)
- [contains_any](contains_any.md)
- [ToolRouter](ToolRouter.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [router_prompt_for_allowlist](router_prompt_for_allowlist.md)
- [router_detects_docs_intent](router_detects_docs_intent.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
