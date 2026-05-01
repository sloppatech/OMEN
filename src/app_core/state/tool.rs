use crate::agent::tools::ToolCall;
use crate::ui::tool_log::ToolLogEntry;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct ToolState {
    pub pending_tool_call: Option<ToolCall>,
    pub tool_confirm_index: usize,
    pub executing_tool_name: Option<String>,
    pub executing_tool_since: Option<Instant>,
    pub tool_call_log: Vec<ToolLogEntry>,
}

impl Default for ToolState {
    fn default() -> Self {
        Self {
            pending_tool_call: None,
            tool_confirm_index: 0,
            executing_tool_name: None,
            executing_tool_since: None,
            tool_call_log: Vec::new(),
        }
    }
}

impl ToolState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_to_log(&mut self, entry: ToolLogEntry) {
        self.tool_call_log.push(entry);
        if self.tool_call_log.len() > 20 {
            self.tool_call_log.remove(0);
        }
    }

    pub fn begin_tool(&mut self, name: String) {
        self.executing_tool_name = Some(name);
        self.executing_tool_since = Some(Instant::now());
    }

    pub fn end_tool(&mut self) {
        self.executing_tool_name = None;
        self.executing_tool_since = None;
    }
}
