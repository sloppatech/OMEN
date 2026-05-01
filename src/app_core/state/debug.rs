#[derive(Debug, Clone)]
pub struct DebugState {
    pub output: String,
    pub scroll: u16,
    pub autoscroll: bool,
}

impl Default for DebugState {
    fn default() -> Self {
        Self {
            output: String::new(),
            scroll: 0,
            autoscroll: true,
        }
    }
}

impl DebugState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.output.clear();
        self.scroll = 0;
        self.autoscroll = true;
    }

    pub fn enable_autoscroll(&mut self) {
        self.autoscroll = true;
        self.scroll = u16::MAX;
    }

    pub fn disable_autoscroll(&mut self) {
        if self.autoscroll {
            self.autoscroll = false;
            if self.scroll == u16::MAX {
                self.scroll = 0;
            }
        }
    }

    pub fn scroll_up(&mut self, amount: u16) {
        self.disable_autoscroll();
        self.scroll = self.scroll.saturating_sub(amount);
    }

    pub fn scroll_down(&mut self, amount: u16) {
        self.disable_autoscroll();
        self.scroll = self.scroll.saturating_add(amount);
    }

    pub fn cap_output(&mut self) {
        const MAX: usize = 100 * 1024;
        const KEEP: usize = 80 * 1024;
        if self.output.len() > MAX {
            if let Some(nl) = self.output[self.output.len() - KEEP..].find('\n') {
                let drop_to = self.output.len() - KEEP + nl + 1;
                self.output.drain(..drop_to);
            }
        }
    }

    pub fn append(&mut self, text: &str) {
        self.output.push_str(text);
        self.cap_output();
        if self.autoscroll {
            self.scroll = u16::MAX;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::DebugState;

    #[test]
    fn disabling_autoscroll_normalizes_sentinel_before_manual_scroll() {
        let mut state = DebugState::default();
        state.enable_autoscroll();

        state.scroll_down(10);
        assert!(!state.autoscroll);
        assert_eq!(state.scroll, 10);

        state.enable_autoscroll();
        state.scroll_up(1);
        assert!(!state.autoscroll);
        assert_eq!(state.scroll, 0);
    }

    #[test]
    fn reset_clears_output_and_restores_safe_scroll_defaults() {
        let mut state = DebugState::default();
        state.output = "hello".to_string();
        state.enable_autoscroll();

        state.reset();
        assert!(state.output.is_empty());
        assert_eq!(state.scroll, 0);
        assert!(state.autoscroll);
    }
}
