pub struct ContextStatusTool {
    tokens_used: Arc<AtomicUsize>,
    seen_artifact_count: Arc<AtomicUsize>,
}

#[async_trait]
impl Tool for ContextStatusTool {
    fn name(&self) -> &str { "context_status" }
    fn description(&self) -> &str {
        "Reports current context window usage: tokens used, max, margin, and how full the window is. \
         Call this to check if you are approaching the context limit before doing more work. \
         Also includes the latest prompt-assembly profile and manifest counts when available."
    }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "session_id": { "type": "string", "description": "Optional session id. The core will inject the current session id when available." }
            },
            "required": []
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String> {
        let used    = self.tokens_used.load(Ordering::Relaxed);
        let seen    = self.seen_artifact_count.load(Ordering::Relaxed);
        let max     = config.llm.context_length;
        let margin  = config.llm.context_safety_margin;
        let budget  = max.saturating_sub(margin);
        let avail   = budget.saturating_sub(used);
        let pct     = if budget > 0 { used * 100 / budget } else { 100 };
        let ca_max  = config.context_assembly.max_seen_artifacts;
        let session_id = args
            .get("session_id")
            .and_then(|v| v.as_str())
            .or_else(|| args.get("__omen_session_id").and_then(|v| v.as_str()));
        let assembly = session_id.and_then(crate::app_core::prompt_assembly::last_assembly_snapshot);

        let status = if pct >= 90 {
            "CRITICAL — context almost full. Wrap up or start a new session."
        } else if pct >= 75 {
            "WARNING — context is getting full. Avoid large tool outputs."
        } else if pct >= 50 {
            "MODERATE — roughly half the context is used."
        } else {
            "OK — plenty of context remaining."
        };

        let assembly_block = if let Some(snapshot) = assembly {
            format!(
                "\n\
                 Last assembly:\n\
                 Profile:   {:>7}\n\
                 Included:  {:>7}\n\
                 Dropped:   {:>7}\n\
                 Tokens:    {:>7}\n",
                snapshot.profile,
                snapshot.included_count,
                snapshot.dropped_count,
                snapshot.total_tokens
            )
        } else {
            "\nLast assembly:\n(unavailable for this session)\n".to_string()
        };

        Ok(format!(
            "Context window status:\n\
             \n\
             Used:      {:>7} tokens\n\
             Budget:    {:>7} tokens  (max {} - margin {})\n\
             Available: {:>7} tokens\n\
             Usage:     {:>7}%\n\
             \n\
             Seen artifacts (dedup index): {}/{}\n\
             {}\
             Status: {}",
            used, budget, max, margin, avail, pct, seen, ca_max, assembly_block, status
        ))
    }
}
