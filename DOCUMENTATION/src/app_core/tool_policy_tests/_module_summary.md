# Module: `src/app_core/tool_policy_tests`

## Purpose
This module contains tests for the tool policy decision logic. It validates how security configurations, confirmation requirements, and session allowances influence execution decisions between auto-execution and user prompting.

## Architecture
The module is implemented in a single source file `decide.rs`. It imports dependencies via `super` to access core policy types and configuration structures required to evaluate command and tool execution policies.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`base_security`](decide/base_security.md) | `fn` | Creates a default `SecurityConfig` with restricted command permissions and configurable confirmation requirements. This function initializes a safe execution environment by allowing only the "ls" command by default. |
| [`execute_command_autoexec_when_confirmation_disabled_and_command_allowed`](decide/execute_command_autoexec_when_confirmation_disabled_and_command_allowed.md) | `fn` | Verifies that the tool policy returns `AutoExecute` when command execution is allowed and user confirmation is disabled. |
| [`execute_command_autoexec_when_confirmation_required_and_session_allowed`](decide/execute_command_autoexec_when_confirmation_required_and_session_allowed.md) | `fn` | Verifies that the `execute_command` tool is automatically executed when the command exists in the session's allowed list, even if confirmation is generally required. This test confirms that valid session commands bypass the interactive confirmation prompt under specific security policies. |
| [`execute_command_prompts_if_command_not_allowed`](decide/execute_command_prompts_if_command_not_allowed.md) | `fn` | This test function verifies that the `ToolPolicy::decide` method returns a `PromptUser` decision when an untrusted or restricted security context attempts to execute a command with dangerous arguments (e.g., `rm -rf /`). It confirms that user intervention is required for potentially destructive operations under current security policies. |
| [`execute_command_prompts_when_confirmation_required_and_only_globally_allowed`](decide/execute_command_prompts_when_confirmation_required_and_only_globally_allowed.md) | `fn` | Verifies that the `ToolPolicy::decide` method returns a `PromptUser` decision when an `execute_command` tool is called under global security settings requiring confirmation. This test ensures user interaction is mandated even when commands are globally permitted, provided specific confirmation logic applies. |
| [`non_command_tool_autoexec_when_session_allowed`](decide/non_command_tool_autoexec_when_session_allowed.md) | `fn` | Verifies that a tool named "read_file" is automatically executed when it is explicitly listed in the `session_allowed_tools` configuration of the security policy. This test confirms the auto-execution behavior for allowed non-command tools during an active session. |
| [`non_command_tool_prompts_when_confirmation_required`](decide/non_command_tool_prompts_when_confirmation_required.md) | `fn` | This test verifies that the `ToolPolicy` returns a `PromptUser` decision when a tool call (such as reading a file) is made and security confirmation is required. It ensures the system correctly prompts the user before executing potentially sensitive operations on non-command tools. |

## Dependencies
- `super`


## Entry Points
- `base_security` — Creates a default SecurityConfig with restricted permissions. - `execute_command_autoexec_when_confirmation_disabled_and_command_allowed` — Verifies AutoExecute for allowed commands without confirmation. - `execute_command_autoexec_when_confirmation_required_and_session_allowed` — Verifies auto-execution for session-allowed commands despite global requirements. - `execute_command_prompts_if_command_not_allowed` — Verifies PromptUser for restricted contexts or dangerous arguments. - `execute_command_prompts_when_confirmation_required_and_only_globally_allowed` — Verifies PromptUser under global confirmation settings. - `non_command_tool_autoexec_when_session_allowed` — Verifies auto-execution for explicitly session-allowed tools. - `non_command_tool_prompts_when_confirmation_required` — Verifies PromptUser for non-command tools when confirmation is required.
