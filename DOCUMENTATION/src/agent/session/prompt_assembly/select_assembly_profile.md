## select_assembly_profile

**Syntax:**
```rs
select_assembly_profile(&self) -> (ContextAssemblyProfileKind, ContextAssemblyProfileConfig)
```

**Description:**
Determines the appropriate assembly context type and configuration by analyzing the last user query and recent chat history for specific keywords or error patterns.

**Parameters:**
- `&self` — Reference to the agent's state containing history and configuration data.

**Returns:**
A tuple containing the determined `ContextAssemblyProfileKind` (the category of assembly required) and the corresponding `ContextAssemblyProfileConfig` used for that kind.

**Example:**
```rs
// Determines if the current query suggests a replay, documentation search, or debugging context.
let (kind, config) = self.select_assembly_profile();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [contains_any_ascii](contains_any_ascii.md)
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
<!-- OMEN:SEE_ALSO:END -->
