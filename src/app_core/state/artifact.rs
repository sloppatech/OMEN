use crate::ui::artifact::Artifact;

pub struct ArtifactState {
    pub active: Option<Artifact>,
    pub last_width: u16,
    pub last_height: u16,
}

impl Default for ArtifactState {
    fn default() -> Self {
        Self {
            active: None,
            last_width: 40,
            last_height: 10,
        }
    }
}

impl ArtifactState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.active = None;
    }
}
