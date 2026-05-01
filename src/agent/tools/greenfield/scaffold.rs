use std::path::{Path, PathBuf};
use std::process::Command;
use crate::agent::tools::greenfield::brief::Brief;
use crate::agent::tools::greenfield::research::ResearchFindings;

pub struct ScaffoldGenerator;

impl ScaffoldGenerator {
    pub async fn generate(project_root: PathBuf, brief: &Brief, stack_name: &str, research_findings: Option<&ResearchFindings>) -> Result<(), String> {
        let project_path = project_root.join("new_project"); 
        
        // 1. Project Initialization (Phase 3.1)
        println!("🚀 Initializing project: {}", stack_name);
        if stack_name.contains("Rust") {
            let mut cmd = Command::new("cargo");
            cmd.arg("new").arg(&project_path);
            Self::run_command(cmd).await?;
        } else if stack_name.contains("Go") {
            std::fs::create_dir_all(&project_path).map_err(|e| e.to_string())?;
            let mut cmd = Command::new("go");
            cmd.arg("mod").arg("init").arg("project");
            Self::run_command(cmd).await?;
        } else {
            return Err("Unsupported stack for auto-initialization in this MVP".to_string());
        }

        // 2. Copy Brief (Phase 3.1)
        let omen_dir = project_path.join(".omen");
        std::fs::create_dir_all(&omen_dir).map_err(|e| e.to_string())?;
        
        let brief_source_path = project_root.join(".omen/brief.yaml");
        if brief_source_path.exists() {
            let content = std::fs::read_to_string(&brief_source_path).map_err(|e| e.to_string())?;
            std::fs::write(omen_dir.join("brief.yaml"), content).map_err(|e| e.to_string())?;
        }
        
        // 3. Baseline CI & Test Hook (Phase 3.2)
        Self::generate_baseline_test(&project_path, stack_name).await?;

        // 4. Git Integration (Phase 3.3)
        let mut git_init = Command::new("git");
        git_init.arg("init").arg(&project_path);
        Self::run_command(git_init).await?;

        let mut git_add = Command::new("git");
        git_add.arg("add").arg(".").arg(&project_path);
        Self::run_command(git_add).await?;

        let mut git_cmd = Command::new("git");
        git_cmd.arg("commit").arg("-m").arg("Initial scaffold").arg(&project_path);
        Self::run_command(git_cmd).await?;

        // TODO: Implement Research-driven modifications (Phase 4)
        if let Some(findings) = research_findings {
            println!("🔍 Applying research-to-scaffold logic for {} findings...", findings.findings.len());
        }

        Ok(())
    }

    async fn generate_baseline_test(project_path: &Path, stack_name: &str) -> Result<(), String> {
        if stack_name.contains("Rust") {
            let test_file = project_path.join("tests/baseline_test.rs");
            std::fs::create_dir_all(test_file.parent().unwrap()).map_err(|e| e.to_string())?;
            std::fs::write(test_file, "#[test]\nfn test_baseline() {\n    assert!(true);\n}")
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    async fn run_command(mut cmd: Command) -> Result<(), String> {
        let output = cmd.output().map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).to_string());
        }
        Ok(())
    }
}
