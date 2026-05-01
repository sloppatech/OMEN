## Finding

**Syntax:**
```rs
pub struct Finding {
    pub topic: String,
    pub summary: String,
    pub relevance: String,
    pub citations: Vec<Citation>,
}
```

**Description:**
Represents a specific discovery or piece of information identified during the research process.

**Parameters:**
- `topic` — The subject matter of the finding.
- `summary` — A brief overview of the discovered information.
- `relevance` — An assessment of how closely the finding relates to the research query.
- `citations` — A collection of references supporting the finding.

**Example:**
```rs
let discovery = Finding {
    topic: String::from("Memory Safety"),
    summary: String::from("Rust uses ownership to ensure safety."),
    relevance: String::from("High"),
    citations: vec![citation_a, citation_b],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Citation](Citation.md)
- [ResearchFindings](ResearchFindings.md)
<!-- OMEN:SEE_ALSO:END -->
