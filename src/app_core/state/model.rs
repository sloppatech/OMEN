use std::time::Instant;

#[derive(Clone)]
pub struct UIModelState {
    pub loaded_id: Option<String>,
    pub available: Vec<String>,
    pub declined_load: bool,
    pub pending_change: Option<String>,
    pub unload_confirm_index: usize,
    pub generating_since: Option<Instant>,
    pub pending_chunk_count: usize,
    pub last_toks_per_sec: Option<f32>,
}

impl Default for UIModelState {
    fn default() -> Self {
        Self {
            loaded_id: None,
            available: Vec::new(),
            declined_load: false,
            pending_change: None,
            unload_confirm_index: 0,
            generating_since: None,
            pending_chunk_count: 0,
            last_toks_per_sec: None,
        }
    }
}

impl UIModelState {
    pub fn start_generating(&mut self) {
        self.generating_since = Some(Instant::now());
        self.pending_chunk_count = 0;
    }

    pub fn stop_generating(&mut self) {
        self.generating_since = None;
    }

    pub fn increment_chunks(&mut self) {
        self.pending_chunk_count += 1;
    }

    pub fn calculate_toks_per_sec(&mut self) {
        if let Some(since) = self.generating_since {
            let secs = since.elapsed().as_secs_f32();
            if secs > 0.1 && self.pending_chunk_count > 0 {
                self.last_toks_per_sec = Some(self.pending_chunk_count as f32 / secs);
            }
        }
    }
}
