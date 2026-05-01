pub struct CreatePlanTool {
    pub plan: SharedPlan,
}

#[async_trait]
impl Tool for CreatePlanTool {
    fn name(&self) -> &str { "create_plan" }

    fn description(&self) -> &str {
        "Create a structured plan for a multi-step task. Call this BEFORE starting to execute \
        complex tasks. The plan will be shown to the user for confirmation. Each step should be \
        a single, concrete, actionable item. After creating the plan, present it to the user and \
        wait for their go-ahead before proceeding."
    }

    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "title": {
                    "type": "string",
                    "description": "A short title describing the overall task."
                },
                "steps": {
                    "type": "array",
                    "description": "Ordered list of steps to complete the task.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "description": {
                                "type": "string",
                                "description": "A single concrete action to take."
                            }
                        },
                        "required": ["description"]
                    },
                    "minItems": 1
                }
            },
            "required": ["title", "steps"]
        })
    }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String> {
        let title = args["title"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Missing 'title'"))?
            .to_string();

        let steps_val = args["steps"]
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("Missing 'steps' array"))?;

        let step_descriptions: Vec<String> = steps_val
            .iter()
            .filter_map(|s| s["description"].as_str().map(|d| d.to_string()))
            .collect();

        if step_descriptions.is_empty() {
            return Err(anyhow::anyhow!("Plan must have at least one step"));
        }

        let plan = Plan::new(title, step_descriptions);
        let checklist = plan.format_checklist();
        *self.plan.lock() = Some(plan);

        Ok(format!(
            "Plan created.\n\n{}\n\nPresent this plan to the user and wait for their confirmation before executing any steps.",
            checklist
        ))
    }
}

