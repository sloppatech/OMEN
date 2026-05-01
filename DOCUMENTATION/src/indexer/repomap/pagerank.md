## pagerank

**Syntax:**
```rs
fn pagerank(
        &self,
        graph: &HashMap<String, HashMap<String, f64>>,
        chat_files: &HashSet<String>,
    ) -> HashMap<String, f64>
```

**Description:**
Computes PageRank scores for nodes in a dependency graph. Applies personalization weights to boost files listed in `chat_files` and iterates 50 times with a damping factor of 0.85.

**Parameters:**
- `graph` — Directed weighted graph where keys are source node identifiers and values map target nodes to edge weights.
- `chat_files` — Set of file identifiers that receive increased initial weight in the personalization vector.

**Returns:**
Map containing each node identifier from the input graph mapped to its final computed PageRank score (f64).

**Example:**
```rs
// Compute scores for current repository map
let scores = self.pagerank(&dependency_graph, &chat_files);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [Tag](Tag.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [load_tags](load_tags.md)
- [build_defines](build_defines.md)
<!-- OMEN:SEE_ALSO:END -->
