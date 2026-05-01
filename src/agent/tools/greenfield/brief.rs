use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Brief {
    pub project_name: String,
    pub description: String,
    pub target_platform: TargetPlatform,
    pub primary_use: PrimaryUse,
    pub performance_requirements: PerformanceRequirement,
    pub existing_integrations: Vec<String>,
    pub constraints: Constraints,
    pub success_criteria: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum TargetPlatform {
    Linux,
    Windows,
    MacOS,
    Web,
    Embedded,
    CrossPlatform,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum PrimaryUse {
    Cli,
    WebService,
    Library,
    DesktopApp,
    Firmware,
    Other,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum PerformanceRequirement {
    None,
    Moderate,
    High,
    RealTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Constraints {
    pub language_preference: Option<String>,
    pub must_use: Vec<String>,
    pub must_avoid: Vec<String>,
}

impl Brief {
    pub fn save_to_file(&self, path: PathBuf) -> std::io::Result<()> {
        let yaml = serde_yaml::to_string(self).unwrap();
        std::fs::write(path, yaml)
    }

    pub fn load_from_file(path: PathBuf) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let brief: Brief = serde_yaml::from_str(&content).unwrap();
        Ok(brief)
    }
}
