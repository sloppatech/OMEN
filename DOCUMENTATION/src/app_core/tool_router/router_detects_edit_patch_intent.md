## router_detects_edit_patch_intent

**Syntax:**
```rs
fn router_detects_edit_patch_intent()
```

**Description:**
This test function verifies that the `HeuristicToolRouter` correctly identifies an intent to edit a patch when provided with a "fix regression in tool policy" request. It asserts that the resulting intent is set to `EditPatch` and that the allowlist includes both `search_replace` and `write_file` tools.

**Parameters:**
None

**Returns:**
None (This is a test function).

**Example:**
```rs
// Usage in a unit test context:
fn router_detects_edit_patch_intent() {
    let d = HeuristicToolRouter::decide("fix regression in tool policy").unwrap();
    assert_eq!(d.intent, RouterIntent::EditPatch);
    assert!(d.allowlist.contains("search_replace"));
    assert!(d.allowlist.contains("write_file"));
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
