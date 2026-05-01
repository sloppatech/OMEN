use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionInfo {
    pub id: String,
    pub model: String,
    pub created_at: DateTime<Utc>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionListState {
    pub cursor: usize,
    pub available: Vec<SessionInfo>,
    pub delete_confirm: bool,
    pub delete_confirm_sel: usize,
    pub delete_mode: bool,
    pub marked: Vec<bool>,
}

impl Default for SessionListState {
    fn default() -> Self {
        Self {
            cursor: 0,
            available: Vec::new(),
            delete_confirm: false,
            delete_confirm_sel: 1,
            delete_mode: false,
            marked: Vec::new(),
        }
    }
}

impl SessionListState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn close_dialog(&mut self) {
        self.delete_confirm = false;
        self.delete_mode = false;
    }

    pub fn refresh_marked(&mut self) {
        self.marked = vec![false; self.available.len()];
    }

    pub fn mark_all(&mut self) {
        self.marked = vec![true; self.available.len()];
    }

    pub fn unmark_all(&mut self) {
        self.marked = vec![false; self.available.len()];
    }

    pub fn toggle_mark(&mut self) {
        if let Some(m) = self.marked.get_mut(self.cursor) {
            *m = !*m;
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor < self.available.len().saturating_sub(1) {
            self.cursor += 1;
        }
    }

    pub fn clamp_cursor(&mut self) {
        if self.cursor >= self.available.len() {
            self.cursor = self.available.len().saturating_sub(1);
        }
    }
}
