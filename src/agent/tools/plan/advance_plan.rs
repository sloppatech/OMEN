pub struct AdvancePlanTool {
    pub plan: SharedPlan,
}

#[async_trait]
impl Tool for AdvancePlanTool {
    fn name(&self) -> &str { "advance_plan" }

    fn description(&self) -> &str {
        "Mark a plan step as completed, skipped, or failed and advance to the next step. Call this after \
        finishing a step. The plan status will be updated and the next step will become active."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "step_id": {
                    "type": "integer",
                    "description": "The ID of the step that was just completed."
                },
                "status": {
                    "type": "string",
                    "enum": ["completed", "skipped", "failed"],
                    "description": "The final status of this step. Defaults to 'completed'."
                }
            },
            "required": ["step_id"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String> {
        let step_id = args["step_id"]
            .as_u64()
            .ok_or_else(|| anyhow::anyhow!("Missing 'step_id'"))?
            as usize;

        let status_str = args["status"].as_str().unwrap_or("completed");
        let status = match status_str {
            "skipped" => Some(crate::agent::plan::PlanStepStatus::Skipped),
            "failed" => Some(crate::agent::plan::PlanStepStatus::Failed),
            _ => Some(crate::agent::plan::PlanStepStatus::Completed),
        };

        let mut guard = self.plan.lock();
        match guard.as_mut() {
            None => Ok("Error: No active plan. Call create_plan first.".to_string()),
            Some(plan) => match plan.advance(step_id, status) {
                Ok(msg) => Ok(msg),
                Err(e) => Ok(format!("Error: {}", e)),
            },
        }
    }
}

