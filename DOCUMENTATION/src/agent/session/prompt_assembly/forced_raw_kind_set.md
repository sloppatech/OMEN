## forced_raw_kind_set

**Syntax:**
```rs
fn forced_raw_kind_set(profile_cfg: &ContextAssemblyProfileConfig) -> HashSet<ArtifactKind>
```

**Description:**
Retrieves a set of `ArtifactKind` values mandated by the provided profile configuration, converting raw string labels into their corresponding kinds.

**Parameters:**
- `profile_cfg` — The assembly profile configuration containing potential forced artifact kind labels.

**Returns:**
A `HashSet<ArtifactKind>` containing all unique artifact kinds specified in the profile's force list.

**Example:**
```rs
// Assuming 'config' is an initialized ContextAssemblyProfileConfig
let required_kinds = forced_raw_kind_set(&config);
// required_kinds now contains a set of ArtifactKinds derived from config.force_raw_kinds
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [artifact_kind_from_label](artifact_kind_from_label.md)
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
<!-- OMEN:SEE_ALSO:END -->
