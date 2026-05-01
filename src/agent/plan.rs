use parking_lot::Mutex;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub enum PlanStepStatus {
    Pending,
    InProgress,
    Completed,
    Skipped,
    Failed,
}

#[derive(Debug, Clone)]
pub struct PlanStep {
    pub id: usize,
    pub description: String,
    pub status: PlanStepStatus,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub title: String,
    pub steps: Vec<PlanStep>,
}

impl Plan {
    pub fn new(title: String, step_descriptions: Vec<String>) -> Self {
        let steps = step_descriptions
            .into_iter()
            .enumerate()
            .map(|(i, desc)| PlanStep {
                id: i + 1,
                description: desc,
                status: if i == 0 {
                    PlanStepStatus::InProgress
                } else {
                    PlanStepStatus::Pending
                },
            })
            .collect();
        Self { title, steps }
    }

    pub fn format_checklist(&self) -> String {
        let mut lines = vec![format!("## Plan: \"{}\"", self.title)];
        for step in &self.steps {
            let marker = match step.status {
                PlanStepStatus::Pending => "[ ]",
                PlanStepStatus::InProgress => "[~]",
                PlanStepStatus::Completed => "[x]",
                PlanStepStatus::Skipped => "[-]",
                PlanStepStatus::Failed => "[!]",
            };
            lines.push(format!("{} {}. {}", marker, step.id, step.description));
        }
        lines.join("\n")
    }

    pub fn format_for_system_prompt(&self) -> String {
        let checklist = self.format_checklist();
        let current = self
            .steps
            .iter()
            .find(|s| s.status == PlanStepStatus::InProgress);
        let mut msg = format!("## Active Plan\n{}", checklist);
        if let Some(step) = current {
            msg.push_str(&format!(
                "\n\nYou are currently executing step {}. When this step is complete, \
                call advance_plan with step_id: {} to mark it done and proceed to the next step. \
                Do not skip steps without calling advance_plan.",
                step.id, step.id
            ));
        } else if self
            .steps
            .iter()
            .all(|s| s.status == PlanStepStatus::Completed)
        {
            msg.push_str("\n\nAll steps are complete. Summarize what was accomplished.");
        }
        msg
    }

    /// Mark a step as Completed and advance the next Pending step to InProgress.
    /// Returns the updated checklist string on success, or an error message.
    pub fn advance(
        &mut self,
        step_id: usize,
        status: Option<PlanStepStatus>,
    ) -> Result<String, String> {
        let (pos, current_status) = {
            let step = self.steps.iter().enumerate().find(|(_, s)| s.id == step_id);
            match step {
                None => return Err(format!("Step {} not found in plan.", step_id)),
                Some((i, s)) => (i, s.status.clone()),
            }
        };

        if current_status == PlanStepStatus::Completed
            || current_status == PlanStepStatus::Skipped
            || current_status == PlanStepStatus::Failed
        {
            return Ok(format!(
                "Step {} already has status {:?}. Current plan status:\n\n{}",
                step_id,
                current_status,
                self.format_checklist()
            ));
        }

        // Mark this step with the new status (default to Completed)
        let new_status = status.unwrap_or(PlanStepStatus::Completed);
        self.steps[pos].status = new_status.clone();

        // Find the next Pending step and mark it InProgress
        if let Some(next) = self
            .steps
            .iter_mut()
            .find(|s| s.status == PlanStepStatus::Pending)
        {
            next.status = PlanStepStatus::InProgress;
        }

        Ok(format!(
            "Step {} marked as {:?}.\n\n{}",
            step_id,
            new_status,
            self.format_checklist()
        ))
    }
}

pub type SharedPlan = Arc<Mutex<Option<Plan>>>;
