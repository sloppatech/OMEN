## ResearchFindings

**Syntax:**
```rs
pub struct ResearchFindings {
    pub queries_run: usize,
    pub sources_retrieved: usize,
    pub findings: Vec<Finding>,
    pub library_entries_added: usize,
}
```

**Description:**
Contains the aggregated metrics and collected data resulting from a completed research execution.

**Parameters:**
- `queries_run` — The total number of search queries performed during the process.
- `sources_retrieved` — The count of unique information sources accessed.
- `findings` — A collection of individual `Finding` objects identified during research.
- `library_entries_added` — The number of new entries successfully committed to the library.

**Example:**
```rs
let results = ResearchFindings {
    queries_run: 3,
    sources_retrieved: 10,
    findings: vec![finding_a, finding_b],
    library_entries_added: 2,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Finding](Finding.md)
- [Citation](Citation.md)
<!-- OMEN:SEE_ALSO:END -->
