use super::*;

fn base_security(require_confirmation: bool) -> SecurityConfig {
    SecurityConfig {
        allowed_commands: vec!["ls".into()],
        require_confirmation,
        restrict_to_cwd: false,
        session_allowed_commands: Vec::new(),
        session_allowed_tools: Vec::new(),
        session_allow_unsafe_selfmod: false,
        max_steps: 50,
    }
}

#[test]
fn non_command_tool_prompts_when_confirmation_required() {
    let security = base_security(true);
    let call = ToolCall {
        name: "read_file".into(),
        arguments: serde_json::json!({"path": "Cargo.toml"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::PromptUser
    );
}

#[test]
fn non_command_tool_autoexec_when_session_allowed() {
    let mut security = base_security(true);
    security.session_allowed_tools.push("read_file".into());
    let call = ToolCall {
        name: "read_file".into(),
        arguments: serde_json::json!({"path": "Cargo.toml"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::AutoExecute
    );
}

#[test]
fn execute_command_prompts_if_command_not_allowed() {
    let security = base_security(false);
    let call = ToolCall {
        name: "execute_command".into(),
        arguments: serde_json::json!({"command": "rm -rf /"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::PromptUser
    );
}

#[test]
fn execute_command_autoexec_when_confirmation_disabled_and_command_allowed() {
    let security = base_security(false);
    let call = ToolCall {
        name: "execute_command".into(),
        arguments: serde_json::json!({"command": "ls -la"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::AutoExecute
    );
}

#[test]
fn execute_command_prompts_when_confirmation_required_and_only_globally_allowed() {
    let security = base_security(true);
    let call = ToolCall {
        name: "execute_command".into(),
        arguments: serde_json::json!({"command": "ls -la"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::PromptUser
    );
}

#[test]
fn execute_command_autoexec_when_confirmation_required_and_session_allowed() {
    let mut security = base_security(true);
    security.session_allowed_commands.push("ls".into());
    let call = ToolCall {
        name: "execute_command".into(),
        arguments: serde_json::json!({"command": "ls -la"}),
        id: "tc-1".into(),
    };
    assert_eq!(
        ToolPolicy::decide(&security, &call),
        ToolPolicyDecision::AutoExecute
    );
}
