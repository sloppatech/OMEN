## apply_profile_to_artifact

**Syntax:**
```rs
apply_profile_to_artifact(mut artifact: ContextArtifact, profile_kind: ContextAssemblyProfileKind, profile_cfg: &ContextAssemblyProfileConfig) -> ContextArtifact
```

**Description:**
Modifies the priority of a given `ContextArtifact` based on whether its kind is listed in the provided profile's boosted kinds, and applies specific deprioritization rules for patch or evaluation processes.

**Parameters:**
- `artifact` — The artifact to be potentially modified.
- `profile_kind` — The type of assembly process currently running (e.g., patching, evaluating).
- `profile_cfg` — The configuration settings defining how profiles affect artifacts.

**Returns:**
A new `ContextArtifact` instance with potentially updated priority levels based on the profile rules.

**Example:**
```rs
let modified_artifact = apply_profile_to_artifact(
    my_artifact, 
    assembly_kind, 
    &config
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
- [last_assembly_snapshot](last_assembly_snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
