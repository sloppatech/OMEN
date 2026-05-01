## TargetPlatform

**Syntax:**
```rs
pub enum TargetPlatform {
    Linux,
    Windows,
    MacOS,
    Web,
    Embedded,
    CrossPlatform,
}
```

**Description:**
Defines the supported operating systems and execution environments for agent deployment.

**Example:**
```rs
let platform = TargetPlatform::Linux;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Brief](Brief.md)
- [PrimaryUse](PrimaryUse.md)
- [PerformanceRequirement](PerformanceRequirement.md)
- [Constraints](Constraints.md)
- [save_to_file](save_to_file.md)
- [load_from_file](load_from_file.md)
<!-- OMEN:SEE_ALSO:END -->
