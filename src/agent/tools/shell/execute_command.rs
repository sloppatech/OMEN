pub struct ShellTool;
#[async_trait]
impl Tool for ShellTool {
    fn name(&self) -> &str { "execute_command" }
    fn description(&self) -> &str { "Execute a shell command. Use this for building, testing, or running code. Only allowed commands will be executed." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": { 
                "command": { 
                    "type": "string", 
                    "description": "The shell command to execute (e.g., 'ls', 'cargo test', 'python3 script.py')." 
                } 
            },
            "required": ["command"]
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let cmd = args["command"].as_str().ok_or_else(|| anyhow::anyhow!("Missing command"))?;
        let cmd_base = cmd.split_whitespace().next().unwrap_or("");
        
        let is_allowed = security.allowed_commands.iter().any(|allowed| allowed == cmd || allowed == cmd_base)
            || security.session_allowed_commands.iter().any(|allowed| allowed == cmd || allowed == cmd_base);
            
        if !is_allowed {
            return Err(anyhow::anyhow!("Command '{}' not allowed. You must ask the user to allow it or add it to the allowed list.", cmd));
        }
        let output = if cfg!(target_os = "windows") {
            Command::new("cmd").args(["/C", cmd]).output()?
        } else {
            Command::new("sh").args(["-c", cmd]).output()?
        };
        let exit_code = output.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        Ok(format!("EXIT_CODE:{}\nSTDOUT:\n{}\n\nSTDERR:\n{}", exit_code, stdout, stderr))
    }
}

