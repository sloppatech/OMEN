## PrimaryUse

**Syntax:**
```rs
pub enum PrimaryUse {
    Cli,
    WebService,
    Library,
    DesktopApp,
    Firmware,
    Other,
}
```

**Description:**
Specifies the intended primary execution environment or deployment platform for a software project.

**Example:**
```rs
let target_env = PrimaryUse::WebService;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Brief](Brief.md)
- [TargetPlatform](TargetPlatform.md)
- [PerformanceRequirement](PerformanceRequirement.md)
- [Constraints](Constraints.md)
- [save_to_file](save_to_file.md)
- [load_from_file](load_from_file.md)
<!-- OMEN:SEE_ALSO:END -->
