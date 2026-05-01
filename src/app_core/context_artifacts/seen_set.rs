use super::CompressionMode;

#[derive(Debug, Clone)]
pub struct SeenEntry {
    pub source: String,
    pub representation: CompressionMode,
    pub basis_hash: Option<String>,
    pub content_hash: String,
}

/// Session-scoped index that tracks which context artifacts have already been
/// sent to the model. Used to avoid re-sending equivalent content and to
/// enable delta-aware rereads when a source has changed since last exposure.
pub struct SeenSet {
    entries: Vec<SeenEntry>,
    max_entries: usize,
}

impl SeenSet {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }

    /// True when the exact same source+content has already been sent this session.
    pub fn is_duplicate(&self, source: &str, content_hash: &str) -> bool {
        self.entries
            .iter()
            .any(|e| e.source == source && e.content_hash == content_hash)
    }

    /// True when the source was seen in any representation, regardless of content.
    pub fn has_seen_source(&self, source: &str) -> bool {
        self.entries.iter().any(|e| e.source == source)
    }

    /// Returns the basis hash from the most recent exposure of `source`, if any.
    /// Used to construct delta views: "show me what changed since basis X".
    pub fn last_basis_for(&self, source: &str) -> Option<&str> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.source == source)
            .and_then(|e| e.basis_hash.as_deref())
    }

    /// Returns the content hash from the most recent exposure of `source`, if any.
    pub fn last_content_hash_for(&self, source: &str) -> Option<&str> {
        self.entries
            .iter()
            .rev()
            .find(|e| e.source == source)
            .map(|e| e.content_hash.as_str())
    }

    /// Record that an artifact was included in a prompt assembly.
    pub fn record(
        &mut self,
        source: &str,
        representation: &CompressionMode,
        basis_hash: Option<String>,
        content_hash: &str,
    ) {
        if self.entries.len() >= self.max_entries {
            self.entries.remove(0);
        }
        self.entries.push(SeenEntry {
            source: source.to_string(),
            representation: representation.clone(),
            basis_hash,
            content_hash: content_hash.to_string(),
        });
    }

    pub fn reset(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
