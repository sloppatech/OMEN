[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## router_prompt_for_allowlist

**Syntax:**
```rs
pub fn router_prompt_for_allowlist(query: &str, allow: &HashSet<String>) -> String;
```

**Description:**
Constructs a system prompt for the tool router by combining user input with a sorted list of permitted tools and usage guidelines. This function ensures the router only references tools explicitly included in the `allow` set.

**Parameters:**
- `query` — The user's original request or question to be logged in the prompt.
- `allow` — A `HashSet` containing the names of tools currently available for use by the router.

**Returns:**
A formatted string representing the complete system prompt, including status headers, the query, sorted tool list, and operational rules.

**Example:**
```rs
let allowed = vec!["grep", "read_file"].iter().cloned().collect::<HashSet<String>>();
let prompt = router_prompt_for_allowlist("Find where 'error' occurs", &allowed);
// Returns: "[ROUTER] Tool Router is active for this turn.\n[ROUTER] query: Find where 'error' occurs\n..."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RouterIntent](RouterIntent.md)
- [RouterDecision](RouterDecision.md)
- [ToolRouter](ToolRouter.md)
- [HeuristicToolRouter](HeuristicToolRouter.md)
- [contains_any](contains_any.md)
- [decide](decide.md)
- [router_detects_docs_intent](router_detects_docs_intent.md)
- [router_detects_indexing_intent](router_detects_indexing_intent.md)
<!-- OMEN:SEE_ALSO:END -->
