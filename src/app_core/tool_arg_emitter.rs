use crate::app_core::interfaces::DomainError;
use crate::app_core::interfaces::LlmProvider;
use crate::llm::Message;
use serde_json::Value;

use crate::agent::tools::ToolCall;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepairReport {
    pub repaired_count: usize,
}

#[derive(Debug, Clone)]
pub struct ToolSchema {
    pub description: String,
    pub parameters: Value,
}

pub fn schema_map_by_tool_name(
    tool_schemas: &[Value],
) -> std::collections::BTreeMap<String, ToolSchema> {
    let mut out: std::collections::BTreeMap<String, ToolSchema> = std::collections::BTreeMap::new();
    for s in tool_schemas {
        let Some(f) = s.get("function") else { continue };
        let Some(name) = f.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let desc = f
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let params = f
            .get("parameters")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({}));
        out.insert(
            name.to_string(),
            ToolSchema {
                description: desc,
                parameters: params,
            },
        );
    }
    out
}

pub fn validate_args_basic(schema: &Value, args: &Value) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    let want_obj = schema
        .get("type")
        .and_then(|v| v.as_str())
        .map(|t| t == "object")
        .unwrap_or(true);
    if want_obj && !args.is_object() {
        errs.push("arguments must be a JSON object".to_string());
        return errs;
    }

    let required: Vec<String> = schema
        .get("required")
        .and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    if let Some(obj) = args.as_object() {
        for r in required {
            if !obj.contains_key(&r) {
                errs.push(format!("missing required field: {}", r));
            }
        }

        if let Some(props) = schema.get("properties").and_then(|v| v.as_object()) {
            for (k, prop) in props {
                let Some(val) = obj.get(k) else { continue };
                let Some(t) = prop.get("type").and_then(|v| v.as_str()) else {
                    continue;
                };
                let ok = match t {
                    "string" => val.is_string(),
                    "boolean" => val.is_boolean(),
                    "integer" => val.as_i64().is_some() || val.as_u64().is_some(),
                    "number" => val.is_number(),
                    "array" => val.is_array(),
                    "object" => val.is_object(),
                    _ => true,
                };
                if !ok {
                    errs.push(format!("field '{}' must be type {}", k, t));
                }
            }
        }
    }

    errs
}

fn extract_first_json_object(text: &str) -> Option<Value> {
    if let Ok(v) = serde_json::from_str::<Value>(text.trim()) {
        if v.is_object() {
            return Some(v);
        }
    }
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    let slice = &text[start..=end];
    let Ok(v) = serde_json::from_str::<Value>(slice) else {
        return None;
    };
    if v.is_object() {
        Some(v)
    } else {
        None
    }
}

async fn repair_tool_call_args_if_needed(
    llm: &dyn LlmProvider,
    query: &str,
    tool_name: &str,
    tool_desc: &str,
    tool_schema: &Value,
    tool_args: &Value,
    errors: &[String],
) -> Result<Option<Value>, DomainError> {
    let sys = Message {
        role: "system".into(),
        content: "You are OMEN Tool Argument Emitter.\nReturn ONLY a JSON object with tool arguments.\nNo markdown, no commentary, no code fences.\nIf you are unsure, choose safe minimal defaults that satisfy the schema.\nNever invent file paths; prefer relative paths and request the smallest scope needed."
            .to_string(),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    };
    let user = Message {
        role: "user".into(),
        content: format!(
            "User query:\n{}\n\nTool:\nname: {}\ndescription: {}\n\nSchema (JSON):\n{}\n\nCurrent arguments (JSON):\n{}\n\nValidation errors:\n- {}\n\nReturn repaired arguments JSON object now.",
            query.trim(),
            tool_name,
            tool_desc,
            serde_json::to_string_pretty(tool_schema).unwrap_or_else(|_| "{}".to_string()),
            serde_json::to_string_pretty(tool_args).unwrap_or_else(|_| "{}".to_string()),
            errors.join("\n- ")
        ),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    };

    let resp = llm.chat_complete(vec![sys, user], Vec::new()).await?;
    let content = resp
        .get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let repaired = extract_first_json_object(&content);
    Ok(repaired)
}

pub async fn repair_calls_if_needed(
    llm: &dyn LlmProvider,
    query: &str,
    tool_schemas: &[Value],
    calls: Vec<ToolCall>,
) -> Result<(Vec<ToolCall>, RepairReport), DomainError> {
    let schema_map = schema_map_by_tool_name(tool_schemas);
    let mut repaired_count = 0usize;

    let mut out_calls: Vec<ToolCall> = Vec::new();
    for mut tc in calls {
        if let Some(schema) = schema_map.get(&tc.name) {
            let errs = validate_args_basic(&schema.parameters, &tc.arguments);
            if !errs.is_empty() {
                if let Some(new_args) = repair_tool_call_args_if_needed(
                    llm,
                    query,
                    &tc.name,
                    &schema.description,
                    &schema.parameters,
                    &tc.arguments,
                    &errs,
                )
                .await?
                {
                    let repaired_errs = validate_args_basic(&schema.parameters, &new_args);
                    if repaired_errs.is_empty() {
                        tc.arguments = new_args;
                        repaired_count += 1;
                    }
                }
            }
        }
        out_calls.push(tc);
    }

    Ok((out_calls, RepairReport { repaired_count }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_core::interfaces::{LlmModelInfo, StreamEvent};
    use async_trait::async_trait;
    use tokio::sync::mpsc;

    struct MockLlm {
        content: String,
    }

    #[async_trait]
    impl LlmProvider for MockLlm {
        async fn list_models(&self) -> Result<Vec<String>, DomainError> {
            Ok(Vec::new())
        }
        async fn list_model_inventory(&self) -> Result<Vec<LlmModelInfo>, DomainError> {
            Ok(Vec::new())
        }
        async fn chat_complete(
            &self,
            _messages: Vec<Message>,
            _tools: Vec<Value>,
        ) -> Result<Value, DomainError> {
            Ok(serde_json::json!({"choices":[{"message":{"content": self.content}}]}))
        }
        async fn chat_complete_stream(
            &self,
            _messages: Vec<Message>,
            _tools: Vec<Value>,
            _sender: mpsc::Sender<StreamEvent>,
        ) -> Result<(), DomainError> {
            Ok(())
        }
        async fn embeddings(&self, _model: &str, _input: &str) -> Result<Vec<f32>, DomainError> {
            Ok(Vec::new())
        }
        async fn load_model(
            &self,
            _model_id: &str,
            _context_length: Option<usize>,
        ) -> Result<(), DomainError> {
            Ok(())
        }
        async fn unload_model(&self, _model_id: &str) -> Result<(), DomainError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn repair_fills_missing_required_field() {
        let schemas = vec![serde_json::json!({
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "Read a file",
                "parameters": {
                    "type": "object",
                    "properties": { "path": { "type": "string" } },
                    "required": ["path"]
                }
            }
        })];

        let calls = vec![ToolCall {
            name: "read_file".to_string(),
            arguments: serde_json::json!({}),
            id: "tc".to_string(),
        }];

        let llm = MockLlm {
            content: "{\"path\":\"Cargo.toml\"}".to_string(),
        };

        let (repaired, report) = repair_calls_if_needed(&llm, "read cargo", &schemas, calls)
            .await
            .unwrap();
        assert_eq!(report.repaired_count, 1);
        assert_eq!(repaired[0].arguments["path"], "Cargo.toml");
    }
}
