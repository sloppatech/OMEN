use super::Session;
use crate::llm::Message;
use anyhow::Result;
use std::sync::atomic::Ordering;

fn write_warn(msg: String) -> std::io::Result<()> {
    use std::io::Write;
    let ts = chrono::Utc::now().to_rfc3339();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("error.log")?;
    writeln!(f, "{} [WARN][Compaction] {}", ts, msg)
}

const CONTEXT_BOUNDARY_HEADING: &str = "## Context boundary (files active before summary)";

impl Session {
    pub fn record_file_read(&mut self, path: &str) {
        let p = path.trim();
        if p.is_empty() {
            return;
        }
        if !self.files_read_since_compaction.iter().any(|x| x == p) {
            self.files_read_since_compaction.push(p.to_string());
        }
    }

    pub fn record_file_modified(&mut self, path: &str) {
        let p = path.trim();
        if p.is_empty() {
            return;
        }
        if !self.files_modified_since_compaction.iter().any(|x| x == p) {
            self.files_modified_since_compaction.push(p.to_string());
        }
    }

    /// Proactively compact the in-memory conversation history by summarizing and removing
    /// the oldest messages until the estimated token usage falls under `target_pct` of the
    /// context budget. This is intended for ADR0007 "pressure management" and is invoked
    /// after an agent turn completes.
    pub async fn pressure_compact_history(&mut self, target_pct: usize) -> Result<usize> {
        let (context_length, context_safety_margin, context_keep_last_messages, keep_recent_tokens) = {
            let cfg = self.client.get_config();
            (
                cfg.context_length,
                cfg.context_safety_margin,
                cfg.context_keep_last_messages,
                cfg.keep_recent_tokens,
            )
        };
        let budget = context_length.saturating_sub(context_safety_margin).max(1);
        let target_pct = target_pct.clamp(10, 95);
        let target_tokens = budget.saturating_mul(target_pct) / 100;
        // Leave headroom for the summary message growing as we integrate more content.
        let target_tokens = target_tokens.saturating_sub(512).max(256);

        if self.history.len() <= 2 {
            return Ok(0);
        }

        // Compute current total estimate including the summary message (if present).
        let mut total: usize = self.history.iter().map(Self::estimate_message_tokens).sum();
        if !self.context_summary.trim().is_empty() {
            let summary_msg = Message {
                role: "system".into(),
                content: format!(
                    "Conversation summary (paged context):\n{}",
                    self.context_summary.trim()
                ),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            };
            total += Self::estimate_message_tokens(&summary_msg);
        }

        if total <= target_tokens {
            return Ok(0);
        }

        // Evict from the oldest tail (excluding the main system prompt at index 0), but
        // keep the last N messages as configured to preserve immediate local context.
        let keep_last = context_keep_last_messages.max(4);
        let tail_len = self.history.len().saturating_sub(1);
        if tail_len <= keep_last {
            return Ok(0);
        }
        let mut max_evictable = tail_len - keep_last;
        if keep_recent_tokens > 0 {
            let protected_start = self.keep_recent_cut_index(keep_recent_tokens, keep_last);
            max_evictable = max_evictable.min(protected_start.saturating_sub(1));
        }

        let mut evicted: Vec<Message> = Vec::new();
        let mut evict_count = 0usize;
        while total > target_tokens && evict_count < max_evictable {
            let msg = self.history.get(1 + evict_count).cloned();
            let Some(m) = msg else { break };
            total = total.saturating_sub(Self::estimate_message_tokens(&m));
            evicted.push(m);
            evict_count += 1;
        }

        if evicted.is_empty() {
            return Ok(0);
        }

        // Generate/update the running summary before removing history.
        // If the summarizer model is unavailable (e.g. user switched models mid-session),
        // degrade gracefully: still evict history without a summary rather than blocking.
        if let Err(e) = self.update_context_summary(&evicted).await {
            let _ = write_warn(format!("Context summarization skipped (model unavailable): {e}"));
        }

        // Now drop the summarized prefix from history.
        self.history.drain(1..=evict_count);
        self.cap_history();
        Ok(evict_count)
    }

    pub fn estimated_context_fill_pct(&self) -> usize {
        let cfg = self.client.get_config();
        let budget = cfg
            .context_length
            .saturating_sub(cfg.context_safety_margin)
            .max(1);

        let mut total: usize = self.history.iter().map(Self::estimate_message_tokens).sum();
        if !self.context_summary.trim().is_empty() {
            let summary_msg = Message {
                role: "system".into(),
                content: format!(
                    "Conversation summary (paged context):\n{}",
                    self.context_summary.trim()
                ),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            };
            total += Self::estimate_message_tokens(&summary_msg);
        }

        total.saturating_mul(100) / budget
    }

    pub(super) fn estimate_tokens(s: &str) -> usize {
        // Heuristic token estimate: ~4 characters per token for English-ish text.
        // This is intentionally simple and fast; it’s used only to keep requests
        // within an approximate context budget.
        (s.chars().count() / 4).max(1)
    }

    pub(super) fn estimate_message_tokens(msg: &Message) -> usize {
        let mut total = 8; // role + framing overhead
        total += Self::estimate_tokens(&msg.content);
        if let Some(name) = &msg.name {
            total += Self::estimate_tokens(name);
        }
        if let Some(tc) = &msg.tool_calls {
            if let Ok(s) = serde_json::to_string(tc) {
                total += Self::estimate_tokens(&s);
            }
        }
        if let Some(id) = &msg.tool_call_id {
            total += Self::estimate_tokens(id);
        }
        total
    }

    fn clamp_message_content(mut msg: Message) -> Message {
        // Avoid pathological cases where a single tool output or artifact dump
        // exceeds the entire context window.
        const MAX_CHARS: usize = 24_000;
        if msg.content.chars().count() > MAX_CHARS {
            let prefix: String = msg.content.chars().take(MAX_CHARS).collect();
            msg.content = format!(
                "{}…\n\n[TRUNCATED: message exceeded {} chars]",
                prefix, MAX_CHARS
            );
        }
        msg
    }

    pub(super) fn strip_context_boundary(summary: &str) -> &str {
        let trimmed = summary.trim();
        if let Some(idx) = trimmed.find("\n## Context boundary") {
            return trimmed[..idx].trim_end();
        }
        if trimmed.starts_with("## Context boundary") {
            return "";
        }
        trimmed
    }

    fn render_context_boundary_block(read: &[String], modified: &[String]) -> String {
        let read = if read.is_empty() {
            "(none)".to_string()
        } else {
            read.join(", ")
        };
        let modified = if modified.is_empty() {
            "(none)".to_string()
        } else {
            modified.join(", ")
        };
        format!(
            "{heading}\nRead: {read}\nModified: {modified}",
            heading = CONTEXT_BOUNDARY_HEADING
        )
    }

    fn snapshot_and_reset_file_activity(&mut self) -> (Vec<String>, Vec<String>) {
        let mut read = self.files_read_since_compaction.clone();
        let mut modified = self.files_modified_since_compaction.clone();
        self.files_read_since_compaction.clear();
        self.files_modified_since_compaction.clear();
        read.sort();
        read.dedup();
        modified.sort();
        modified.dedup();
        (read, modified)
    }

    async fn update_context_summary(&mut self, evicted: &[Message]) -> Result<()> {
        if evicted.is_empty() {
            return Ok(());
        }

        let mut evicted_text = String::new();
        for m in evicted {
            let mut content = m.content.clone();
            let max = if m.role == "tool" { 800 } else { 1200 };
            if content.chars().count() > max {
                content = format!(
                    "{}… [truncated]",
                    content.chars().take(max).collect::<String>()
                );
            }
            evicted_text.push_str(&format!(
                "{}: {}\n\n",
                m.role.to_uppercase(),
                content.trim()
            ));
        }

        let cur = Self::strip_context_boundary(&self.context_summary);
        let prompt = format!(
            "You maintain a compact, structured running summary of the conversation.\n\
            Output ONLY the four sections below, with no preamble or commentary.\n\
            \n\
            FORMAT:\n\
            ## Goal\n\
            <What the user wants to achieve. Keep to 1-2 sentences.>\n\
            \n\
            ## Progress\n\
            <What has been done so far. Bullet points, very brief.>\n\
            \n\
            ## Decisions\n\
            <Key technical decisions, constraints, and user preferences.>\n\
            \n\
            ## NextSteps\n\
            <What remains to be done. Bullet points.>\n\
            \n\
            CURRENT SUMMARY:\n{cur}\n\
            \n\
            NEW MESSAGES TO INTEGRATE:\n{new}\n\
            \n\
            Return ONLY the updated summary in the four-section format above.",
            cur = if cur.is_empty() { "(none)" } else { cur },
            new = evicted_text.trim(),
        );

        let msgs = vec![
            Message {
                role: "system".into(),
                content:
                    "You are a precise summarization engine. Output structured summaries only."
                        .into(),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            },
            Message {
                role: "user".into(),
                content: prompt,
                name: None,
                tool_calls: None,
                tool_call_id: None,
            },
        ];

        let resp = self.client.chat_complete_no_gate(msgs, Vec::new()).await?;
        let summary = resp
            .get("choices")
            .and_then(|c| c.get(0))
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        if summary.is_empty() {
            return Ok(());
        }

        let (read, modified) = self.snapshot_and_reset_file_activity();
        let boundary = Self::render_context_boundary_block(&read, &modified);
        let summary = Self::strip_context_boundary(&summary);
        self.context_summary = if summary.is_empty() {
            boundary
        } else {
            format!(
                "{summary}\n\n{boundary}",
                summary = summary.trim(),
                boundary = boundary.trim()
            )
        };
        self.summary_dirty = true;
        Ok(())
    }

    pub(super) async fn build_paged_messages(&mut self) -> Result<Vec<Message>> {
        // Always keep the original system message at the front.
        let mut out: Vec<Message> = Vec::new();
        if let Some(sys) = self.history.first().cloned() {
            out.push(Self::clamp_message_content(sys));
        }

        // Extract config values before any mutable borrows
        let (
            context_length,
            context_safety_margin,
            context_keep_last_messages,
            context_summarize,
            keep_recent_tokens,
        ) = {
            let cfg = self.client.get_config();
            (
                cfg.context_length,
                cfg.context_safety_margin,
                cfg.context_keep_last_messages,
                cfg.context_summarize,
                cfg.keep_recent_tokens,
            )
        };
        let max_tokens = context_length
            .saturating_sub(context_safety_margin)
            .max(512);

        // Candidate messages (everything after the main system prompt).
        let mut tail: Vec<Message> = self
            .history
            .iter()
            .skip(1)
            .filter(|m| !crate::app_core::prompt_assembly::is_managed_system_message(m))
            .cloned()
            .collect();

        // If it already fits, optionally prepend summary and return.
        let with_summary = |summary: &str, mut msgs: Vec<Message>| -> Vec<Message> {
            if !summary.trim().is_empty() {
                msgs.insert(
                    1,
                    Message {
                        role: "system".into(),
                        content: format!(
                            "Conversation summary (paged context):\n{}",
                            summary.trim()
                        ),
                        name: None,
                        tool_calls: None,
                        tool_call_id: None,
                    },
                );
            }
            msgs.into_iter().map(Self::clamp_message_content).collect()
        };

        // Pre-compute per-message token costs to avoid O(n²) re-sums during eviction.
        let out_tokens: usize = out.iter().map(Self::estimate_message_tokens).sum();
        let tail_costs: Vec<usize> = tail.iter().map(Self::estimate_message_tokens).collect();
        let mut total: usize = out_tokens + tail_costs.iter().sum::<usize>();

        if total <= max_tokens {
            let mut current = out;
            current.extend(tail);
            self.context_tokens_used.store(total, Ordering::Relaxed);
            return Ok(with_summary(&self.context_summary, current));
        }

        // Evict oldest messages until the tail is short enough.
        let keep_last = context_keep_last_messages.max(4);
        let mut max_evictable = tail.len().saturating_sub(keep_last);
        if keep_recent_tokens > 0 {
            let protected_start = self.keep_recent_cut_index(keep_recent_tokens, keep_last);
            // `protected_start` is an index into `self.history`; convert to tail index.
            let protected_tail = protected_start.saturating_sub(1).min(tail.len());
            max_evictable = max_evictable.min(protected_tail);
        }

        let mut evict_count = 0usize;
        while total > max_tokens && evict_count < max_evictable {
            total -= tail_costs[evict_count];
            evict_count += 1;
        }
        let evicted: Vec<Message> = tail.drain(..evict_count).collect();

        if context_summarize {
            if let Err(e) = self.update_context_summary(&evicted).await {
                let _ = write_warn(format!("Context summarization skipped (model unavailable): {e}"));
            }
        }

        // Rebuild with summary (if any). If we still don't fit, drop more without further summarization.
        let mut final_msgs = out;
        if !self.context_summary.trim().is_empty() {
            final_msgs.push(Message {
                role: "system".into(),
                content: format!(
                    "Conversation summary (paged context):\n{}",
                    self.context_summary.trim()
                ),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            });
        }
        final_msgs.extend(tail);
        final_msgs = final_msgs
            .into_iter()
            .map(Self::clamp_message_content)
            .collect();

        let mut final_costs: Vec<usize> = final_msgs
            .iter()
            .map(Self::estimate_message_tokens)
            .collect();
        let mut final_total: usize = final_costs.iter().sum();
        while final_total > max_tokens && final_msgs.len() > 2 {
            // Remove oldest non-system message (skip index 0).
            let cost = final_costs.remove(1);
            final_msgs.remove(1);
            final_total -= cost;
        }

        self.context_tokens_used
            .store(final_total, Ordering::Relaxed);
        Ok(final_msgs)
    }

    pub(super) fn keep_recent_cut_index(
        &self,
        keep_recent_tokens: usize,
        keep_last: usize,
    ) -> usize {
        if keep_recent_tokens == 0 {
            return 1;
        }
        if self.history.len() <= 1 {
            return 1;
        }

        let mut user_indices: Vec<usize> = self
            .history
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, m)| m.role == "user")
            .map(|(i, _)| i)
            .collect();
        if user_indices.is_empty() {
            return 1;
        }
        user_indices.sort();

        let mut accumulated = 0usize;
        let mut candidate = 1usize;
        for i in (1..self.history.len()).rev() {
            accumulated += Self::estimate_message_tokens(&self.history[i]);
            if accumulated >= keep_recent_tokens {
                candidate = user_indices
                    .iter()
                    .copied()
                    .find(|idx| *idx >= i)
                    .unwrap_or(1);
                break;
            }
        }

        let min_start = 1usize;
        let max_start = self.history.len().saturating_sub(keep_last).max(1);
        candidate.clamp(min_start, max_start)
    }
}
