## router_detects_docs_intent

**Syntax:**
```rs
fn router_detects_docs_intent()
```

**Description:**
Verifies that the `HeuristicToolRouter` correctly identifies a query about documentation ingestion as a `Docs` intent and selects the appropriate allowlist entry. This function confirms the routing logic for user queries seeking help with ingesting Lazarus documentation.

**Parameters:**
None

**Returns:**
This is a test procedure and returns no value; it asserts correctness via runtime checks.

**Example:**
```rs
// Minimal usage example (internal test invocation)
router_detects_docs_intent();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterIntent](RouterIntent.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [decide](decide.md)
- [RouterDecision](RouterDecision.md)
- [ToolRouter](ToolRouter.md)
- [contains_any](contains_any.md)
- [router_prompt_for_allowlist](router_prompt_for_allowlist.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
