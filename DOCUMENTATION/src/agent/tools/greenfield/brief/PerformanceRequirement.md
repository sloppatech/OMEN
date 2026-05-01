## PerformanceRequirement

**Syntax:**
```rs
pub enum PerformanceRequirement {
    None,
    Moderate,
    High,
    RealTime,
}
```

**Description:**
Specifies the level of performance constraints and latency requirements applied to a task or system.

**Example:**
```rs
let requirement = PerformanceRequirement::High;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Brief](Brief.md)
- [TargetPlatform](TargetPlatform.md)
- [PrimaryUse](PrimaryUse.md)
- [Constraints](Constraints.md)
- [save_to_file](save_to_file.md)
- [load_from_file](load_from_file.md)
<!-- OMEN:SEE_ALSO:END -->
