use crate::app_core::health_logs::AuditLogLine;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthTab {
    Summary,
    Events,
    Tools,
}

impl Default for HealthTab {
    fn default() -> Self {
        Self::Summary
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HealthOverlayState {
    pub tab: HealthTab,
    pub scroll: u16,
    pub audit_tail: Vec<AuditLogLine>,
    pub last_load_error: Option<String>,
}

impl HealthOverlayState {
    pub fn tab_index(&self) -> usize {
        match self.tab {
            HealthTab::Summary => 0,
            HealthTab::Events => 1,
            HealthTab::Tools => 2,
        }
    }

    pub fn set_tab_index(&mut self, idx: usize) {
        self.tab = match idx {
            1 => HealthTab::Events,
            2 => HealthTab::Tools,
            _ => HealthTab::Summary,
        };
        self.scroll = 0;
    }
}
