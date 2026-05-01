## router_detects_indexing_intent

**Syntax:**
```rs
fn router_detects_indexing_intent() -> bool;
```

**Description:**  
Verifies that the `HeuristicToolRouter` correctly identifies an indexing intent when presented with a request containing both graph index and SCP planning operations. It asserts that the resolved router intent is `Indexing` and confirms the presence of required tools in the allowlist.

**Parameters:**
None (this method is a unit test).

**Returns:**
This function returns a boolean indicating whether all assertions pass without panicking; if any assertion fails, the test framework reports an error instead of returning a value.

**Example:**
```rs
// Minimal usage example (unit test invocation)
#[test]
fn router_detects_indexing_intent() {
    let d = HeuristicToolRouter::decide("run graph_index and scp_plan").unwrap();
    assert_eq!(d.intent, RouterIntent::Indexing);
    assert!(d.allowlist.contains("graph_index"));
    assert!(d.allowlist.contains("scp_build"));
}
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
- [router_detects_docs_intent](router_detects_docs_intent.md)
<!-- OMEN:SEE_ALSO:END -->
