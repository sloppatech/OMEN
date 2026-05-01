## extract_query_tokens

**Syntax:**
```rs
pub fn extract_query_tokens(query: &str) -> Vec<String>
```

**Description:**
Extracts valid identifiers from a query string, returning them as a sorted vector. Only alphanumeric sequences or underscores longer than two characters that start with an alphabetic character are included.

**Parameters:**
- `query` — The input string to parse for tokens.

**Returns:**
A `Vec<String>` containing the extracted unique tokens in sorted order (based on the internal use of `BTreeSet`).

**Example:**
```rs
// Input: "select * from users where name = 'Alice'"
// Output: ["from", "name", "select", "users", "where"]
let tokens = extract_query_tokens("select * from users");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FilePlanItem](FilePlanItem.md)
- [FilePlan](FilePlan.md)
- [plan_files_for_query](plan_files_for_query.md)
<!-- OMEN:SEE_ALSO:END -->
