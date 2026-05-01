[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## prompt\_artifact\_candidates

**Syntax:**
```rs
prompt_artifact_candidates(profile_kind: ContextAssemblyProfileKind, profile_cfg: &ContextAssemblyProfileConfig) -> Vec<ContextArtifact>
```

**Description:**
Gathers and compiles a list of relevant artifacts that should be included in the system prompt context. This process filters existing active artifacts based on type and applies profile-specific transformations to tailor them for the current assembly phase.

**Parameters:**
- `profile_kind` — Specifies the kind of profile being used for artifact assembly (e.g., System, User).
- `profile_cfg` — Configuration details associated with the specified profile, guiding how artifacts should be formatted or modified.

**Returns:**
A vector (`Vec`) of `ContextArtifact`, containing all selected and processed candidates ready to populate the system prompt context.

**Example:**
```rs
// Collects a set of artifacts suitable for prompting the LLM based on current session state.
let candidates = self.prompt_artifact_candidates(ProfileKind::System, &config);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_profile_to_artifact](apply_profile_to_artifact.md)
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
<!-- OMEN:SEE_ALSO:END -->
