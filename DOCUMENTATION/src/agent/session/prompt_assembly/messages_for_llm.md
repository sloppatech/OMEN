## messages_for_llm

**Syntax:**
```rs
async fn messages_for_llm(&mut self) -> Result<Vec<Message>>
```

**Description:**
Assembles and returns a complete, structured list of `Message` objects containing the conversation history, system instructions (including tool definitions), and current assembly plans required for the LLM API call. This method ensures necessary context is injected only when appropriate.

**Returns:**
A `Result` containing a vector of `Message` structures (`Vec<Message>`) ready to be sent to the Language Model. An error is returned if message construction fails.

**Example:**
```rs
match agent_instance.messages_for_llm().await {
    Ok(messages) => {
        // Successfully retrieved messages; proceed with API call
        self.send_to_llm(messages);
    }
    Err(e) => {
        // Handle context building error
        log::error!("Failed to assemble LLM prompt: {}", e);
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [last_assembly_snapshot](last_assembly_snapshot.md)
- [select_assembly_profile](select_assembly_profile.md)
- [assemble_prompt_artifacts](assemble_prompt_artifacts.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
<!-- OMEN:SEE_ALSO:END -->
