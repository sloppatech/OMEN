#[derive(serde::Deserialize)]
struct ScriptToolManifest {
    name: String,
    description: String,
    command: String,
    #[serde(default)]
    schema: serde_json::Value,
}

pub struct ScriptTool {
    name: String,
    description: String,
    command: String,
    schema: serde_json::Value,
}

#[async_trait]
impl Tool for ScriptTool {
    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn schema(&self) -> serde_json::Value { self.schema.clone() }

    async fn execute(&self, args: serde_json::Value, _security: &SecurityConfig, _config: &Config) -> Result<String> {
        use tokio::io::AsyncWriteExt;
        use tokio::process::Command;

        let input = serde_json::to_string(&args)?;
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(&self.command)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()?;

        if let Some(stdin) = child.stdin.take() {
            let mut stdin = tokio::io::BufWriter::new(stdin);
            stdin.write_all(input.as_bytes()).await?;
            stdin.shutdown().await?;
        }

        let output = child.wait_with_output().await?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

        if !output.status.success() {
            return Err(anyhow::anyhow!(
                "Plugin tool '{}' failed ({}): {}",
                self.name,
                output.status,
                stderr.trim()
            ));
        }

        Ok(if stdout.trim().is_empty() && !stderr.trim().is_empty() {
            stderr
        } else {
            stdout
        })
    }
}

fn load_script_tools(plugins_dir: &std::path::Path) -> Vec<Box<dyn Tool>> {
    let mut tools: Vec<Box<dyn Tool>> = Vec::new();
    let entries = match std::fs::read_dir(plugins_dir) {
        Ok(e) => e,
        Err(_) => return tools,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
            continue;
        }
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let manifest: ScriptToolManifest = match serde_yaml::from_str(&content) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let schema = if manifest.schema.is_null() || manifest.schema == serde_json::Value::Null {
            serde_json::json!({ "type": "object", "properties": {} })
        } else {
            manifest.schema
        };
        tools.push(Box::new(ScriptTool {
            name: manifest.name,
            description: manifest.description,
            command: manifest.command,
            schema,
        }));
    }
    tools
}

