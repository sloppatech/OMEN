use crate::agent::session::Session;
use crate::agent::tools::ToolCall;
use crate::app_core::interfaces::LlmProvider;
use crate::config::Config;
use crate::llm::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::Mutex as TokioMutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoaSelectionReport {
    pub candidate_count: usize,
    pub selected_index: usize,
    pub selected_size_est: usize,
    pub selected_temperature: Option<f32>,
    pub discarded_no_toolcall: usize,
    pub discarded_invalid_tool_count: usize,
    pub discarded_wrong_tool: usize,
    pub discarded_schema_invalid: usize,
    pub candidates: Vec<MoaCandidateOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoaCandidateOutcome {
    pub idx: usize,
    pub temperature: Option<f32>,
    pub tool_name: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub schema_ok: Option<bool>,
    pub size_est: Option<usize>,
    pub discard_reason: Option<String>, // no_toolcall | invalid_tool_count | wrong_tool | schema_invalid
    pub changes_count: Option<usize>,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone)]
struct Candidate {
    idx: usize,
    temp: Option<f32>,
    call: ToolCall,
    size_est: usize,
    schema_ok: bool,
}

pub async fn select_selfmod_plan_call(
    llm: &dyn LlmProvider,
    session: &Arc<TokioMutex<Session>>,
    query: &str,
    tool_schemas: &[Value],
    config: &Config,
) -> Option<(ToolCall, MoaSelectionReport)> {
    let count = config.selfmod.candidate_count.clamp(1, 5);
    if count <= 1 {
        return None;
    }
    let selfmod_tool_schema = selfmod_plan_tool_schema(tool_schemas)?;
    let schema_map = crate::app_core::tool_arg_emitter::schema_map_by_tool_name(
        std::slice::from_ref(&selfmod_tool_schema),
    );
    let selfmod_schema = schema_map.get("selfmod_plan")?.parameters.clone();

    let base_temp = llm.sampling_temperature();
    let base = base_temp.unwrap_or(0.7);
    let step = config.selfmod.candidate_temperature_step;

    let mut candidates: Vec<Candidate> = Vec::new();
    let mut outcomes: Vec<MoaCandidateOutcome> = Vec::new();
    let mut discarded_no_toolcall = 0usize;
    let mut discarded_invalid_tool_count = 0usize;
    let mut discarded_wrong_tool = 0usize;
    let mut discarded_schema_invalid = 0usize;

    for idx in 0..count {
        let temp = (base + (idx as f32) * step).clamp(0.0, 2.0);

        let mut messages = {
            let mut guard = session.lock().await;
            match guard.messages_for_llm().await {
                Ok(m) => m,
                Err(_) => {
                    discarded_no_toolcall += 1;
                    outcomes.push(MoaCandidateOutcome {
                        idx,
                        temperature: Some(temp),
                        tool_name: None,
                        tool_calls: Vec::new(),
                        schema_ok: None,
                        size_est: None,
                        discard_reason: Some("no_toolcall".to_string()),
                        changes_count: None,
                        paths: Vec::new(),
                    });
                    continue;
                }
            }
        };
        messages.push(moa_candidate_system_message(idx, count, query));

        let resp = match llm
            .chat_complete_with_sampling(messages, vec![selfmod_tool_schema.clone()], temp)
            .await
        {
            Ok(v) => v,
            Err(_) => {
                discarded_no_toolcall += 1;
                outcomes.push(MoaCandidateOutcome {
                    idx,
                    temperature: Some(temp),
                    tool_name: None,
                    tool_calls: Vec::new(),
                    schema_ok: None,
                    size_est: None,
                    discard_reason: Some("no_toolcall".to_string()),
                    changes_count: None,
                    paths: Vec::new(),
                });
                continue;
            }
        };
        let tool_calls = extract_tool_calls_from_chat_response(&resp);
        if tool_calls.is_empty() {
            discarded_no_toolcall += 1;
            outcomes.push(MoaCandidateOutcome {
                idx,
                temperature: Some(temp),
                tool_name: None,
                tool_calls: Vec::new(),
                schema_ok: None,
                size_est: None,
                discard_reason: Some("no_toolcall".to_string()),
                changes_count: None,
                paths: Vec::new(),
            });
            continue;
        }
        if tool_calls.len() != 1 {
            discarded_invalid_tool_count += 1;
            outcomes.push(MoaCandidateOutcome {
                idx,
                temperature: Some(temp),
                tool_name: tool_calls.first().map(|tc| tc.name.clone()),
                tool_calls,
                schema_ok: None,
                size_est: None,
                discard_reason: Some("invalid_tool_count".to_string()),
                changes_count: None,
                paths: Vec::new(),
            });
            continue;
        }
        let tc = tool_calls.into_iter().next()?;
        if tc.name != "selfmod_plan" {
            discarded_wrong_tool += 1;
            outcomes.push(MoaCandidateOutcome {
                idx,
                temperature: Some(temp),
                tool_name: Some(tc.name.clone()),
                tool_calls: vec![tc],
                schema_ok: None,
                size_est: None,
                discard_reason: Some("wrong_tool".to_string()),
                changes_count: None,
                paths: Vec::new(),
            });
            continue;
        }

        let errs =
            crate::app_core::tool_arg_emitter::validate_args_basic(&selfmod_schema, &tc.arguments);
        let schema_ok = errs.is_empty();
        let size_est = estimate_change_size(&tc.arguments);
        let (changes_count, paths) = summarize_changes(&tc.arguments);
        if !schema_ok {
            discarded_schema_invalid += 1;
        }
        outcomes.push(MoaCandidateOutcome {
            idx,
            temperature: Some(temp),
            tool_name: Some(tc.name.clone()),
            tool_calls: vec![tc.clone()],
            schema_ok: Some(schema_ok),
            size_est: Some(size_est),
            discard_reason: if schema_ok {
                None
            } else {
                Some("schema_invalid".to_string())
            },
            changes_count: Some(changes_count),
            paths,
        });

        candidates.push(Candidate {
            idx,
            temp: Some(temp),
            size_est,
            schema_ok,
            call: tc,
        });
    }

    if candidates.is_empty() {
        return None;
    }

    let selection = config.selfmod.candidate_selection.to_ascii_lowercase();
    let selected = match selection.as_str() {
        "first_passing" => candidates
            .iter()
            .find(|c| c.schema_ok)
            .unwrap_or(&candidates[0])
            .clone(),
        "min_diff" => candidates
            .iter()
            .min_by_key(|c| c.size_est)
            .unwrap()
            .clone(),
        "min_diff_passing" => {
            if let Some(best) = candidates
                .iter()
                .filter(|c| c.schema_ok)
                .min_by_key(|c| c.size_est)
            {
                best.clone()
            } else {
                candidates
                    .iter()
                    .min_by_key(|c| c.size_est)
                    .unwrap()
                    .clone()
            }
        }
        _ => candidates
            .iter()
            .find(|c| c.schema_ok)
            .unwrap_or(&candidates[0])
            .clone(),
    };

    Some((
        selected.call.clone(),
        MoaSelectionReport {
            candidate_count: count,
            selected_index: selected.idx,
            selected_size_est: selected.size_est,
            selected_temperature: selected.temp,
            discarded_no_toolcall,
            discarded_invalid_tool_count,
            discarded_wrong_tool,
            discarded_schema_invalid,
            candidates: outcomes,
        },
    ))
}

fn selfmod_plan_tool_schema(tool_schemas: &[Value]) -> Option<Value> {
    tool_schemas
        .iter()
        .find(|schema| {
            schema
                .get("function")
                .and_then(|v| v.get("name"))
                .and_then(|v| v.as_str())
                == Some("selfmod_plan")
        })
        .cloned()
}

fn moa_candidate_system_message(idx: usize, count: usize, query: &str) -> Message {
    Message {
        role: "user".into(),
        content: format!(
            "[MOA] Candidate {}/{} for the SAME user request.\n\
Return EXACTLY ONE tool call: selfmod_plan.\n\
Do not call any other tools.\n\
Keep the diff as small as possible while fully solving the task.\n\
Assume you already have sufficient context from the conversation.\n\
\nUser request:\n{}",
            idx + 1,
            count,
            query.trim()
        ),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    }
}

fn extract_tool_calls_from_chat_response(resp: &Value) -> Vec<ToolCall> {
    let msg = resp
        .get("choices")
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("message"));
    let tool_calls = msg.and_then(|v| v.get("tool_calls"));
    let parsed = tool_calls.cloned().and_then(|calls| {
        serde_json::from_value::<Vec<crate::llm::openai_compat::ApiToolCall>>(calls).ok()
    });
    parsed
        .unwrap_or_default()
        .into_iter()
        .map(|tc| ToolCall {
            name: tc.function.name,
            arguments: serde_json::from_str(&tc.function.arguments)
                .unwrap_or_else(|_| Value::String(tc.function.arguments.clone())),
            id: tc.id,
        })
        .collect()
}

fn estimate_change_size(args: &Value) -> usize {
    let mut total = 0usize;
    let Some(changes) = args.get("changes").and_then(|v| v.as_array()) else {
        return total;
    };
    for c in changes {
        if let Some(diff) = c.get("unified_diff").and_then(|v| v.as_str()) {
            total += diff_delta_line_count(diff);
            continue;
        }
        if let Some(blocks) = c.get("search_replace_blocks").and_then(|v| v.as_array()) {
            for b in blocks {
                if let Some(rep) = b.get("replace").and_then(|v| v.as_str()) {
                    total += rep.lines().count().max(1);
                }
            }
            continue;
        }
        if let Some(content) = c.get("new_content").and_then(|v| v.as_str()) {
            total += content.lines().count().max(1);
        }
    }
    total
}

fn diff_delta_line_count(diff: &str) -> usize {
    diff.lines()
        .filter(|l| {
            (l.starts_with('+') && !l.starts_with("+++"))
                || (l.starts_with('-') && !l.starts_with("---"))
        })
        .count()
}

fn summarize_changes(args: &Value) -> (usize, Vec<String>) {
    let Some(changes) = args.get("changes").and_then(|v| v.as_array()) else {
        return (0, Vec::new());
    };
    let mut paths: Vec<String> = changes
        .iter()
        .filter_map(|c| {
            c.get("path")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .collect();
    paths.sort();
    paths.dedup();
    let paths = paths.into_iter().take(8).collect();
    (changes.len(), paths)
}

#[cfg(test)]
#[path = "moa_selfmod_tests.rs"]
mod tests;
