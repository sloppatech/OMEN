#[allow(dead_code)]
use crate::agent::tools::ToolCall;
use crate::llm::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

#[derive(Debug)]
pub enum CommandResult {
    Unit,
    ToolExecution {
        result: String,
        elapsed: Duration,
    },
    ChatStream {
        tool_calls: Vec<crate::agent::tools::ToolCall>,
        finish_reason: Option<String>,
    },
}

impl CommandResult {
    pub fn tool_result(&self) -> Option<&str> {
        match self {
            CommandResult::ToolExecution { result, .. } => Some(result),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentCommand {
    StartChat {
        input: String,
        session_id: String,
        turn_context: Option<String>,
    },
    CompleteChat {
        messages: Vec<Message>,
        tools: Vec<Value>,
    },
    LoadModel {
        model_id: String,
        context_length: Option<usize>,
    },
    UnloadModel {
        model_id: String,
    },
    RefreshModels,
    SaveMessage {
        session_id: String,
        msg: Message,
    },
    CreateSession {
        name: String,
        model: String,
    },
    ListSessions {
        exclude_session_id: Option<String>,
    },
    LoadSession {
        session_id: String,
    },
    DeleteSession {
        session_id: String,
    },
    RenameSession {
        session_id: String,
        name: String,
    },
    ExecuteTool {
        tool_call: ToolCall,
    },
    BeginToolBatch {
        session_id: String,
        calls: Vec<ToolCall>,
    },
    ToolBatchConfirm {
        session_id: String,
        call: ToolCall,
        allow_session: bool,
    },
    ToolBatchDeny {
        session_id: String,
        call: ToolCall,
    },
    LoadAuditTail {
        max_lines: usize,
    },
    SetUnsafeSelfMod {
        enabled: bool,
    },
    IndexCodebase,
    CancelGeneration,
}
