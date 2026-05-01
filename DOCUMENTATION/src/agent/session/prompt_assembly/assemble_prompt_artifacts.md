## assemble_prompt_artifacts

**Syntax:**
```rs
fn assemble_prompt_artifacts(
    &mut self,
    profile_kind: ContextAssemblyProfileKind,
    profile_cfg: &ContextAssemblyProfileConfig,
) -> PromptAssemblyPlan
```

**Description:**
Assembles and plans the final set of prompt artifacts by calculating a token budget and running the context assembler over available candidates. This function updates internal state regarding seen artifacts.

**Parameters:**
- `profile_kind` — Specifies the type or kind of context profile being assembled (e.g., System, User).
- `profile_cfg` — Contains configuration details for the specific assembly run, such as budget percentages and constraints.

**Returns:**
A `PromptAssemblyPlan` detailing how the prompt artifacts should be structured, including token usage and content segments.

**Example:**
```rs
// Assuming 'self' is an initialized session object:
let plan = self.assemble_prompt_artifacts(
    ContextAssemblyProfileKind::System, 
    &my_profile_config
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
- [forced_raw_kind_set](forced_raw_kind_set.md)
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
