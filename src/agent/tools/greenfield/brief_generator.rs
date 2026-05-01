use crate::agent::tools::greenfield::brief::Brief;
use std::path::PathBuf;

pub struct BriefGenerator;

impl BriefGenerator {
    pub async fn generate(&self) -> Result<Brief, String> {
        // TODO: Implement interactive question loop to elicit information from user.
        // For now, return a dummy brief for testing purposes.
        Ok(Brief {
            project_name: "test-project".to_string(),
            description: "A test project".to_string(),
            target_platform: crate::agent::tools::greenfield::brief::TargetPlatform::Linux,
            primary_use: crate::agent::tools::greenfield::brief::PrimaryUse::Cli,
            performance_requirements: crate::agent::tools::greenfield::brief::PerformanceRequirement::None,
            existing_integrations: vec![],
            constraints: crate::agent::tools::greenfield::brief::Constraints {
                language_preference: None,
                must_use: vec![],
                must_avoid: vec![],
            },
            success_criteria: vec![],
        })
    }

    pub fn save_to_project(&self, brief: &Brief, project_root: PathBuf) -> Result<(), String> {
        let omen_dir = project_root.join(".omen");
        if !omen_dir.exists() {
            std::fs::create_dir_all(&omen_dir).map_err(|e| e.to_string())?;
        }
        let brief_path = omen_dir.join("brief.yaml");
        brief.save_to_file(brief_path).map_err(|e| e.to_string())
    }
}
