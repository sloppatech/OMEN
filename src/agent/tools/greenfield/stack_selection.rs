use crate::agent::tools::greenfield::brief::Brief;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct StackChoice {
    pub name: String,
    pub rationale: String,
    pub is_recommended: bool,
}

pub struct StackSelectionPresenter;

impl StackSelectionPresenter {
    pub fn present(&self, project_name: &str, choices: &[StackChoice]) -> String {
        let mut output = String::new();
        output.push_str("┌─────────────────────────────────────────────────────────────────────┐\n");
        output.push_str(&format!("│  Stack selection for: {}                                            │\n", project_name));
        output.push_str("│                                                                     │\n");

        for (i, choice) in choices.iter().enumerate() {
            let marker = if choice.is_recommended { "★ " } else { "  " };
            let line = format!("[{}] {} {}\n", i + 1, marker, choice.name);
            // We need to ensure the text fits or handle wrapping. For simplicity in this MVP, we assume short names.
            output.push_str(&format!("│  {}                                                                │\n", line.trim_end()));
            
            let rationale = format!("      {}", choice.rationale);
            output.push_str(&format!("│      {}\n", rationale)); // This is a bit naive for alignment but follows the spirit
        }

        output.push_str("│  [4]  Enter a different stack                                        │\n");
        output.push_str("│                                                                     │\n");
        output.push_str("└─────────────────────────────────────────────────────────────────────┘\n");
        output
    }
}

pub struct StackSelectionEngine;

impl StackSelectionEngine {
    pub fn select_stacks(brief: &Brief) -> Vec<StackChoice> {
        // TODO: Implement compatibility matrix lookup logic
        vec![
            StackChoice {
                name: "Rust + Clap + Tokio".to_string(),
                rationale: "Best fit for high-performance requirements.".to_string(),
                is_recommended: true,
            },
            StackChoice {
                name: "Go + Cobra".to_string(),
                rationale: "Good alternative with a faster development cycle.".to_string(),
                is_recommended: false,
            },
        ]
    }
}
