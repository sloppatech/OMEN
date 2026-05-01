## rank_tags

**Syntax:**
```rs
fn rank_tags(
    &self,
    tags: &[Tag],
    ranked: &HashMap<String, f64>,
    _defines: &HashMap<String, HashSet<String>>,
    _references: &HashMap<String, Vec<String>>
) -> Vec<(Tag, f64)>
```

**Description:**  
Ranks code tags by aggregating file-level importance scores and sorts them in descending order. Unused parameter arguments are ignored.

**Parameters:**
- `&self` — Instance of the indexer component
- `tags: &[Tag]` — Input collection of tag elements to process
- `ranked: &HashMap<String, f64>` — Precomputed file importance scores keyed by filename
- `_defines: &HashMap...` — Unused parameter (reserved for future use)
- `_references: &HashMap...` — Unused parameter (reserved for future use)

**Returns:**  
Sorted vector of tagged items with calculated relevance scores in descending order.

**Example:**
```rs
// Example usage after collecting tags and file ranks
let ranked_scores = indexer.rank_tags(&tag_list, &file_ranks, &defines_map, &refs_map);
for (tag, score) in ranked_scores {
    println!("{}: {:.2}", tag.name, score);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [new](new.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
<!-- OMEN:SEE_ALSO:END -->
