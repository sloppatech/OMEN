use std::path::PathBuf;

pub struct Artifact {
    pub title: String,
    pub language: String,
    pub buffer: crate::editor_core::EditorBuffer,
    /// Set when the artifact was opened from a file; used for Ctrl+S save.
    pub path: Option<PathBuf>,
}

impl Artifact {
    pub fn new(title: String, language: String, content: &str) -> Self {
        Self {
            title,
            language,
            buffer: crate::editor_core::EditorBuffer::from_text(content),
            path: None,
        }
    }

    pub fn content(&self) -> String {
        self.buffer.to_text()
    }
}
