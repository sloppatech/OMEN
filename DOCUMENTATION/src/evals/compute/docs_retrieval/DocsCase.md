## DocsCase

**Syntax:**
```rs
struct DocsCase {
    name: &'static str,
    query: &'static str,
    crate_filter: Option<&'static str>,
    expected_top1: Option<(&'static str, &'static str)>,
    relevant: Vec<(&'static str, &'static str)>,
    expect_empty: bool,
}
```

**Description:**
Represents a single test case for evaluating documentation retrieval accuracy. It contains the input query, optional filtering criteria, and expected ground-truth results.

**Parameters:**
- `name` — A unique identifier for the test case.
- `query` — The search string used to perform the retrieval.
- `crate_filter` — An optional crate name to restrict the search scope.
- `expected_top1` — An optional tuple containing the expected (crate, item) pair for the highest-ranked result.
- `relevant` — A list of (crate, item) tuples that are considered ground-truth relevant to the query.
- `expect_empty` — A boolean flag indicating if the retrieval is expected to return no results.

**Example:**
```rs
let test_case = DocsCase {
    name: "basic_search",
    query: "std::collections::HashMap",
    crate_filter: Some("std"),
    expected_top1: Some(("std", "collections::HashMap")),
    relevant: vec![("std", "collections::HashMap")],
    expect_empty: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_102_docs_retrieval_relevance](compute_eval_102_docs_retrieval_relevance.md)
<!-- OMEN:SEE_ALSO:END -->
