## select_tags_within_budget

**Syntax:**
```rs
fn select_tags_within_budget(
    &self,
    ranked_tags: &[(Tag, f64)],
    max_tokens: usize,
) -> Vec<(Tag, f64)>
```

**Description:**
Selects the top-scoring tags from a ranked list until adding another tag would exceed the specified token budget. It iterates through the sorted tags, estimating token usage for each entry and stopping immediately if the limit is reached.

**Parameters:**
- `ranked_tags` — A slice of tuples containing `Tag` objects and their associated scores, expected to be in descending order of relevance.
- `max_tokens` — The maximum number of tokens allowed for the selected subset of tags.

**Returns:**
A vector of `(Tag, f64)` tuples representing the selected tags that fit within the token budget.

**Example:**
```rs
// Assuming 'self' contains valid Tag data and a budget of 100 tokens:
let filtered_tags = select_tags_within_budget(&my_indexer, &ranked_list, 100);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [new](new.md)
- [estimate_tokens](estimate_tokens.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
<!-- OMEN:SEE_ALSO:END -->
