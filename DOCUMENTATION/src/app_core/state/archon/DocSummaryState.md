## DocSummaryState

**Syntax:**
```rs
pub struct DocSummaryState {
    pub documented: usize,
    pub total_symbols: usize,
}
```

**Description:**
Holds summary statistics for documentation generation progress within the Archon state. It tracks the number of symbols successfully documented against the total symbol count.

**Parameters:**
None (Struct definition)

**Fields:**
- `documented` — The count of symbols that have been processed and documented.
- `total_symbols` — The total number of symbols identified for documentation.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
