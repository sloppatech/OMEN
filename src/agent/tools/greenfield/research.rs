use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ResearchFindings {
    pub queries_run: usize,
    pub sources_retrieved: usize,
    pub findings: Vec<Finding>,
    pub library_entries_added: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Finding {
    pub topic: String,
    pub summary: String,
    pub relevance: String,
    pub citations: Vec<Citation>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Citation {
    pub url: String,
    pub title: String,
}
