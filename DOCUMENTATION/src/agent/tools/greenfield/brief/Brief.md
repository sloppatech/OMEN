## Brief

**Syntax:**
```rs
pub struct Brief {
    pub project_name: String,
    pub description: String,
    pub target_platform: TargetPlatform,
    pub primary_use: PrimaryUse,
    pub performance_requirements: PerformanceRequirement,
    pub existing_integrations: Vec<String>,
    pub constraints: Constraints,
    pub success_criteria: Vec<String>,
}
```

**Description:**
Defines the high-level requirements, scope, and foundational specifications for a greenfield project.

**Parameters:**
- `project_name` — The unique identifier or title of the project.
- `description` — A detailed overview of the project's purpose and context.
- `target_platform` — The intended deployment environment or hardware architecture.
- `primary_use` — The core functional application or use case for the project.
- `performance_requirements` — Defined benchmarks regarding speed, latency, or throughput.
- `existing_integrations` — A list of external systems or tools that must interface with the project.
- `constraints` — Technical, operational, or environmental limitations and boundaries.
- `success_criteria` — A collection of measurable goals used to validate project completion.

**Example:**
```rs
let brief = Brief {
    project_name: "Alpha".to_string(),
    description: "A high-performance data processor.".to_string(),
    target_platform: TargetPlatform::Linux,
    primary_use: PrimaryUse::BatchProcessing,
    performance_requirements: PerformanceRequirement::LowLatency,
    existing_integrations: vec!["PostgreSQL".to_string()],
    constraints: Constraints::Strict,
    success_criteria: vec!["99th percentile latency < 50ms".to_string()],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [TargetPlatform](TargetPlatform.md)
- [PrimaryUse](PrimaryUse.md)
- [PerformanceRequirement](PerformanceRequirement.md)
- [Constraints](Constraints.md)
- [save_to_file](save_to_file.md)
- [load_from_file](load_from_file.md)
<!-- OMEN:SEE_ALSO:END -->
