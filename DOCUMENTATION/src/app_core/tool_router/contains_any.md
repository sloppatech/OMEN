## contains_any

**Syntax:**
```rs
fn contains_any(haystack_lower: &str, needles: &[&str]) -> bool
```

**Description:**
Checks if the `haystack` string contains any of the substrings provided in the `needles` slice. The function assumes both the haystack and needle strings are already normalized to lowercase for case-insensitive matching.

**Parameters:**
- `haystack_lower` — The source string to search within (must be pre-lowercased).
- `needles` — A slice of string references representing the substrings to look for.

**Returns:**
`true` if at least one substring from the `needles` slice is found within the `haystack`; otherwise, returns `false`.

**Example:**
```rs
let text = "hello world";
let patterns = &["world", "test"];
assert_eq!(contains_any(text.to_lowercase().as_str(), patterns), true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterIntent](RouterIntent.md)
- [RouterDecision](RouterDecision.md)
- [ToolRouter](ToolRouter.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [decide](decide.md)
- [router_prompt_for_allowlist](router_prompt_for_allowlist.md)
- [router_detects_docs_intent](router_detects_docs_intent.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
