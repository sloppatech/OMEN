use crate::llm::Message;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRenderMessage {
    pub is_user: bool,
    pub label: String,
    pub content: String,
    pub transcript_block: String,
    pub raw_start: usize,
    pub raw_end: usize,
}

#[derive(Debug, Clone)]
pub struct InputPaneState {
    pub input_buffer: String,
    /// Character-index cursor within `input_buffer`. Always <= `input_buffer.chars().count()`.
    pub input_cursor: usize,
    pub chat_scroll: u16,
    pub chat_cursor: usize,
    pub chat_selection: Option<(usize, usize)>,
    pub chat_auto_scroll: bool,
    pub history_text_cache: String,
    pub history_char_count: usize,
    pub history_message_ranges: Vec<(bool, usize, usize)>,
    pub history_render_messages: Vec<HistoryRenderMessage>,
    pub history_dirty: bool,
}

impl Default for InputPaneState {
    fn default() -> Self {
        Self {
            input_buffer: String::new(),
            input_cursor: 0,
            chat_scroll: 0,
            chat_cursor: 0,
            chat_selection: None,
            chat_auto_scroll: true,
            history_text_cache: String::new(),
            history_char_count: 0,
            history_message_ranges: Vec::new(),
            history_render_messages: Vec::new(),
            history_dirty: true,
        }
    }
}

impl InputPaneState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn invalidate_history_cache(&mut self) {
        self.history_dirty = true;
    }

    // ── Input buffer helpers ──────────────────────────────────────────────────

    /// Convert a character index to a byte offset in `input_buffer`.
    fn char_to_byte(&self, char_idx: usize) -> usize {
        self.input_buffer
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.input_buffer.len())
    }

    /// Ensure `input_cursor` is within the buffer bounds.
    pub fn clamp_cursor(&mut self) {
        let max = self.input_buffer.chars().count();
        if self.input_cursor > max {
            self.input_cursor = max;
        }
    }

    /// Insert `c` at the current cursor position and advance the cursor.
    pub fn insert_at_cursor(&mut self, c: char) {
        let byte_pos = self.char_to_byte(self.input_cursor);
        self.input_buffer.insert(byte_pos, c);
        self.input_cursor += 1;
    }

    /// Insert a string at the current cursor position and advance past it.
    pub fn insert_str_at_cursor(&mut self, s: &str) {
        let byte_pos = self.char_to_byte(self.input_cursor);
        self.input_buffer.insert_str(byte_pos, s);
        self.input_cursor += s.chars().count();
    }

    /// Delete the character immediately before the cursor (backspace).
    pub fn delete_before_cursor(&mut self) {
        if self.input_cursor == 0 {
            return;
        }
        let end_byte = self.char_to_byte(self.input_cursor);
        // step back one char
        let start_byte = self.char_to_byte(self.input_cursor - 1);
        self.input_buffer.drain(start_byte..end_byte);
        self.input_cursor -= 1;
    }

    /// Delete the character at the cursor position (forward delete).
    pub fn delete_at_cursor(&mut self) {
        let char_count = self.input_buffer.chars().count();
        if self.input_cursor >= char_count {
            return;
        }
        let start_byte = self.char_to_byte(self.input_cursor);
        let end_byte = self.char_to_byte(self.input_cursor + 1);
        self.input_buffer.drain(start_byte..end_byte);
        // cursor stays at same position (now points to next char)
    }

    pub fn move_cursor_left(&mut self) {
        if self.input_cursor > 0 {
            self.input_cursor -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let max = self.input_buffer.chars().count();
        if self.input_cursor < max {
            self.input_cursor += 1;
        }
    }

    pub fn move_cursor_to_start(&mut self) {
        self.input_cursor = 0;
    }

    pub fn move_cursor_to_end(&mut self) {
        self.input_cursor = self.input_buffer.chars().count();
    }

    /// Move cursor to start of the current logical line (before the previous `\n`).
    pub fn move_cursor_line_start(&mut self) {
        let before: String = self.input_buffer.chars().take(self.input_cursor).collect();
        if let Some(nl) = before.rfind('\n') {
            self.input_cursor = before[..nl].chars().count() + 1;
        } else {
            self.input_cursor = 0;
        }
    }

    /// Move cursor to end of the current logical line (before the next `\n` or buffer end).
    pub fn move_cursor_line_end(&mut self) {
        let after: String = self.input_buffer.chars().skip(self.input_cursor).collect();
        if let Some(nl) = after.find('\n') {
            self.input_cursor += nl;
        } else {
            self.input_cursor = self.input_buffer.chars().count();
        }
    }

    pub fn clear_input(&mut self) {
        self.input_buffer.clear();
        self.input_cursor = 0;
    }

    /// Legacy append-to-end helper (still used by snippet expansion path).
    pub fn push_input(&mut self, c: char) {
        self.input_buffer.push(c);
        self.input_cursor = self.input_buffer.chars().count();
    }

    /// Legacy pop-from-end helper.
    pub fn pop_input(&mut self) {
        self.input_buffer.pop();
        self.input_cursor = self.input_buffer.chars().count();
    }

    /// Replace the entire buffer (e.g. snippet expansion) and move cursor to end.
    pub fn set_input(&mut self, text: String) {
        self.input_buffer = text;
        self.input_cursor = self.input_buffer.chars().count();
    }

    fn strip_legacy_injected_user_context(content: &str) -> String {
        let mut rest = content;
        let mut stripped_any = false;
        const PREFIXES: [&str; 2] = [
            "Relevant memory:\n",
            "Relevant past context (vector search):\n",
        ];

        loop {
            let matched = PREFIXES.iter().any(|prefix| rest.starts_with(prefix));
            if !matched {
                break;
            }
            let Some((_, tail)) = rest.split_once("\n\n") else {
                break;
            };
            rest = tail;
            stripped_any = true;
        }

        if stripped_any && !rest.trim().is_empty() {
            rest.to_string()
        } else {
            content.to_string()
        }
    }

    fn history_label(role: &str) -> String {
        match role {
            "assistant" => "OMEN".to_string(),
            other => other.to_uppercase(),
        }
    }

    fn history_content(msg: &Message) -> String {
        if msg.role == "assistant" {
            msg.content
                .trim_start_matches(|c| c == '\n' || c == '\r')
                .trim_end_matches(|c| c == '\n' || c == '\r')
                .to_string()
        } else if msg.role == "user" {
            Self::strip_legacy_injected_user_context(&msg.content)
        } else {
            msg.content.clone()
        }
    }

    // ── History cache ─────────────────────────────────────────────────────────

    pub fn ensure_history_cache(&mut self, chat_history: &[Message]) {
        if self.history_dirty {
            let mut parts: Vec<String> = Vec::new();
            let mut ranges: Vec<(bool, usize, usize)> = Vec::new();
            let mut render_messages: Vec<HistoryRenderMessage> = Vec::new();
            let mut pos = 0usize;

            let mut visible_messages = chat_history
                .iter()
                .filter(|m| m.role != "system" && m.role != "tool")
                .filter(|msg| {
                    !(msg.role == "assistant"
                        && msg.content.trim().is_empty()
                        && msg
                            .tool_calls
                            .as_ref()
                            .map(|t| !t.is_empty())
                            .unwrap_or(false))
                })
                .peekable();

            while let Some(msg) = visible_messages.next() {
                // Hide assistant "tool call" protocol messages from the human chat transcript.
                let label = Self::history_label(&msg.role);
                let content = Self::history_content(msg);
                let transcript_block = format!("{}:\n{}", label, content);
                let char_len = transcript_block.chars().count();

                ranges.push((msg.role == "user", pos, pos + char_len));
                render_messages.push(HistoryRenderMessage {
                    is_user: msg.role == "user",
                    label,
                    content,
                    transcript_block: transcript_block.clone(),
                    raw_start: pos,
                    raw_end: pos + char_len,
                });
                pos += char_len;
                parts.push(transcript_block);
                if visible_messages.peek().is_some() {
                    pos += 2;
                }
            }

            self.history_text_cache = parts.join("\n\n");
            self.history_char_count = self.history_text_cache.chars().count();
            self.history_message_ranges = ranges;
            self.history_render_messages = render_messages;
            self.history_dirty = false;
        }
    }

    pub fn get_history_text(&self) -> String {
        self.history_text_cache.clone()
    }

    pub fn history_render_messages(&self) -> &[HistoryRenderMessage] {
        &self.history_render_messages
    }
}

#[cfg(test)]
#[path = "input_pane_tests/mod.rs"]
mod tests;
