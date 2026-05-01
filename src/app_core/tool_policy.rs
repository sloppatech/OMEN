use crate::agent::tools::ToolCall;
use crate::config::SecurityConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolPolicyDecision {
    AutoExecute,
    PromptUser,
}

pub struct ToolPolicy;

impl ToolPolicy {
    pub fn decide(security: &SecurityConfig, call: &ToolCall) -> ToolPolicyDecision {
        // `execute_command` is special: the tool itself enforces allowed-command lists.
        if call.name == "execute_command" {
            let cmd = call
                .arguments
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let cmd_base = cmd.split_whitespace().next().unwrap_or(cmd);

            let command_is_allowed = security
                .allowed_commands
                .iter()
                .any(|allowed| allowed == cmd || allowed == cmd_base)
                || security
                    .session_allowed_commands
                    .iter()
                    .any(|allowed| allowed == cmd || allowed == cmd_base);

            // If the command isn't allowed yet, we must prompt (so the user can allow once/session),
            // regardless of `require_confirmation`.
            if !command_is_allowed {
                return ToolPolicyDecision::PromptUser;
            }

            // Otherwise, follow the confirmation policy:
            // - require_confirmation=true: only auto-execute if user allowed this command for session
            // - require_confirmation=false: auto-execute
            if security.require_confirmation
                && !security
                    .session_allowed_commands
                    .iter()
                    .any(|allowed| allowed == cmd || allowed == cmd_base)
            {
                ToolPolicyDecision::PromptUser
            } else {
                ToolPolicyDecision::AutoExecute
            }
        } else {
            if security.require_confirmation
                && !security
                    .session_allowed_tools
                    .iter()
                    .any(|t| t == &call.name)
            {
                ToolPolicyDecision::PromptUser
            } else {
                ToolPolicyDecision::AutoExecute
            }
        }
    }
}

#[cfg(test)]
#[path = "tool_policy_tests/mod.rs"]
mod tests;
