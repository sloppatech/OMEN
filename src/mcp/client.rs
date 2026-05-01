use crate::app_core::events::{AppEvent, SystemEvent};
use crate::config::{McpServerConfig, McpTransport};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::Mutex;

#[derive(Debug, Serialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: u64,
    method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct JsonRpcNotification {
    jsonrpc: String,
    method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct JsonRpcResponse {
    #[allow(dead_code)]
    jsonrpc: String,
    id: Option<u64>,
    #[serde(default)]
    result: Option<serde_json::Value>,
    #[serde(default)]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Deserialize)]
struct JsonRpcError {
    code: i64,
    message: String,
}

type PendingMap = Arc<
    std::sync::Mutex<HashMap<u64, tokio::sync::oneshot::Sender<Result<serde_json::Value, String>>>>,
>;

pub struct MCPClient {
    config: McpServerConfig,
    // Stdio transport
    stdin: Arc<Mutex<Option<tokio::process::ChildStdin>>>,
    stdout: Arc<Mutex<Option<BufReader<tokio::process::ChildStdout>>>>,
    // SSE transport
    sse_endpoint: Arc<Mutex<Option<String>>>,
    sse_pending: PendingMap,
    sse_shutdown: Arc<Mutex<Option<tokio::sync::watch::Sender<bool>>>>,
    // Common
    server_info: Arc<Mutex<Option<String>>>,
    tools: Arc<Mutex<Vec<McpToolInfo>>>,
    event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
}

#[derive(Debug, Clone)]
pub struct McpToolInfo {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: Option<serde_json::Value>,
}

impl MCPClient {
    pub fn new(
        config: McpServerConfig,
        event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
    ) -> Self {
        Self {
            config,
            stdin: Arc::new(Mutex::new(None)),
            stdout: Arc::new(Mutex::new(None)),
            sse_endpoint: Arc::new(Mutex::new(None)),
            sse_pending: Arc::new(std::sync::Mutex::new(HashMap::new())),
            sse_shutdown: Arc::new(Mutex::new(None)),
            server_info: Arc::new(Mutex::new(None)),
            tools: Arc::new(Mutex::new(Vec::new())),
            event_bus,
            next_id: Arc::new(std::sync::atomic::AtomicU64::new(1)),
        }
    }

    pub fn name(&self) -> &str {
        &self.config.name
    }

    fn next_id(&self) -> u64 {
        self.next_id
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    }

    // ── Stdio send ────────────────────────────────────────────────────────────

    async fn send_request_stdio(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, String> {
        let id = self.next_id();
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id,
            method: method.to_string(),
            params,
        };
        let json = serde_json::to_string(&request).map_err(|e| e.to_string())?;

        {
            let mut stdin = self.stdin.lock().await;
            let stdin_ref = stdin.as_mut().ok_or("MCP stdin not available")?;
            stdin_ref
                .write_all(json.as_bytes())
                .await
                .map_err(|e| e.to_string())?;
            stdin_ref
                .write_all(b"\n")
                .await
                .map_err(|e| e.to_string())?;
            stdin_ref.flush().await.map_err(|e| e.to_string())?;
        }

        let mut stdout = self.stdout.lock().await;
        let stdout_ref = stdout.as_mut().ok_or("MCP stdout not available")?;
        let mut line = String::new();
        stdout_ref
            .read_line(&mut line)
            .await
            .map_err(|e| e.to_string())?;

        let response: JsonRpcResponse = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        if let Some(err) = response.error {
            return Err(format!("MCP error {}: {}", err.code, err.message));
        }
        Ok(response.result.unwrap_or(serde_json::Value::Null))
    }

    async fn send_notification_stdio(&self, method: &str) -> Result<(), String> {
        let notification = JsonRpcNotification {
            jsonrpc: "2.0".to_string(),
            method: method.to_string(),
            params: None,
        };
        let json = serde_json::to_string(&notification).map_err(|e| e.to_string())?;
        let mut stdin = self.stdin.lock().await;
        let stdin_ref = stdin.as_mut().ok_or("MCP stdin not available")?;
        stdin_ref
            .write_all(json.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        stdin_ref
            .write_all(b"\n")
            .await
            .map_err(|e| e.to_string())?;
        stdin_ref.flush().await.map_err(|e| e.to_string())?;
        Ok(())
    }

    fn sse_host_header(&self) -> Option<String> {
        self.config.host_header.clone()
    }

    // ── SSE send ──────────────────────────────────────────────────────────────

    async fn send_request_sse(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, String> {
        let id = self.next_id();
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id,
            method: method.to_string(),
            params,
        };

        let endpoint = {
            self.sse_endpoint
                .lock()
                .await
                .clone()
                .ok_or("SSE endpoint not ready")?
        };

        let (tx, rx) = tokio::sync::oneshot::channel();
        {
            self.sse_pending.lock().unwrap().insert(id, tx);
        }

        let mut req = reqwest::Client::new()
            .post(&endpoint)
            .header("Content-Type", "application/json");
        if let Some(h) = self.sse_host_header() {
            req = req.header("Host", h);
        }
        let resp = req
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("SSE POST failed: {}", e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            self.sse_pending.lock().unwrap().remove(&id);
            return Err(format!("SSE POST {} — {}", status, body.trim()));
        }

        rx.await
            .map_err(|_| "SSE response channel closed".to_string())?
    }

    async fn send_notification_sse(&self, method: &str) -> Result<(), String> {
        let endpoint = {
            self.sse_endpoint
                .lock()
                .await
                .clone()
                .ok_or("SSE endpoint not ready")?
        };
        let notification = JsonRpcNotification {
            jsonrpc: "2.0".to_string(),
            method: method.to_string(),
            params: None,
        };
        let mut req = reqwest::Client::new()
            .post(&endpoint)
            .header("Content-Type", "application/json");
        if let Some(h) = self.sse_host_header() {
            req = req.header("Host", h);
        }
        req.json(&notification)
            .send()
            .await
            .map_err(|e| format!("SSE notification POST failed: {}", e))?;
        Ok(())
    }

    // ── Dispatch ──────────────────────────────────────────────────────────────

    async fn send_request(
        &self,
        method: &str,
        params: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, String> {
        match self.config.transport {
            McpTransport::Stdio => self.send_request_stdio(method, params).await,
            McpTransport::Sse => self.send_request_sse(method, params).await,
        }
    }

    async fn send_notification(&self, method: &str) -> Result<(), String> {
        match self.config.transport {
            McpTransport::Stdio => self.send_notification_stdio(method).await,
            McpTransport::Sse => self.send_notification_sse(method).await,
        }
    }

    // ── Connect ───────────────────────────────────────────────────────────────

    async fn connect_stdio(&self) -> Result<(), String> {
        let command = if self.config.command.is_empty() {
            return Err("Stdio transport requires a command".to_string());
        } else {
            &self.config.command
        };

        let mut child = tokio::process::Command::new(command)
            .args(&self.config.args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn MCP server {}: {}", self.config.name, e))?;

        let stdin = child.stdin.take().ok_or("Failed to get stdin")?;
        let stdout = child.stdout.take().ok_or("Failed to get stdout")?;

        if let Some(stderr) = child.stderr.take() {
            let name = self.config.name.clone();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stderr);
                let mut line = String::new();
                loop {
                    line.clear();
                    match reader.read_line(&mut line).await {
                        Ok(0) => break,
                        Ok(_) => eprintln!("[MCP {} stderr] {}", name, line.trim()),
                        Err(_) => break,
                    }
                }
            });
        }

        *self.stdin.lock().await = Some(stdin);
        *self.stdout.lock().await = Some(BufReader::new(stdout));
        Ok(())
    }

    async fn connect_sse(&self) -> Result<(), String> {
        let base_url = self
            .config
            .url
            .as_ref()
            .ok_or("SSE transport requires a url field")?
            .trim_end_matches('/')
            .to_string();

        let sse_url = format!("{}/sse", base_url);

        // Channels for signaling when the endpoint event arrives
        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
        let ready_tx = Arc::new(std::sync::Mutex::new(Some(ready_tx)));

        let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
        *self.sse_shutdown.lock().await = Some(shutdown_tx);

        let sse_endpoint = self.sse_endpoint.clone();
        let sse_pending = self.sse_pending.clone();
        let server_name = self.config.name.clone();
        let host_header = self.config.host_header.clone();

        tokio::spawn(async move {
            let mut sse_req = reqwest::Client::new()
                .get(&sse_url)
                .header("Accept", "text/event-stream");
            if let Some(h) = host_header {
                sse_req = sse_req.header("Host", h);
            }
            let response = match sse_req.send().await {
                Ok(r) => r,
                Err(e) => {
                    let msg = format!("SSE connect failed: {}", e);
                    if let Ok(mut g) = ready_tx.lock() {
                        if let Some(tx) = g.take() {
                            let _ = tx.send(Err(msg.clone()));
                        }
                    }
                    eprintln!("[MCP {} SSE] {}", server_name, msg);
                    return;
                }
            };

            let mut stream = response.bytes_stream();
            let mut buf = String::new();
            let mut ev_type = String::new();
            let mut ev_data = String::new();

            loop {
                tokio::select! {
                    _ = shutdown_rx.changed() => {
                        break;
                    }
                    chunk = stream.next() => {
                        let chunk = match chunk {
                            Some(Ok(c)) => c,
                            Some(Err(e)) => {
                                eprintln!("[MCP {} SSE] stream error: {}", server_name, e);
                                break;
                            }
                            None => break,
                        };

                        buf.push_str(&String::from_utf8_lossy(&chunk));

                        while let Some(nl) = buf.find('\n') {
                            let line = buf[..nl].trim_end_matches('\r').to_string();
                            buf = buf[nl + 1..].to_string();

                            if line.is_empty() {
                                // Dispatch event
                                if !ev_data.is_empty() {
                                    match ev_type.as_str() {
                                        "endpoint" => {
                                            // Always rewrite the host to the configured base_url.
                                            // FastMCP sends an absolute URL with its local address
                                            // (e.g. http://127.0.0.1:8081/messages/?session_id=...)
                                            // which would be wrong when connecting to a remote host.
                                            let endpoint = if ev_data.starts_with("http") {
                                                // Keep only the path+query, prepend our base_url
                                                if let Ok(parsed) = reqwest::Url::parse(&ev_data) {
                                                    let path_and_query = parsed.path().to_string()
                                                        + parsed.query().map(|q| format!("?{}", q)).as_deref().unwrap_or("");
                                                    format!("{}{}", base_url, path_and_query)
                                                } else {
                                                    ev_data.clone()
                                                }
                                            } else {
                                                format!("{}{}", base_url, ev_data)
                                            };
                                            *sse_endpoint.lock().await = Some(endpoint);
                                            if let Ok(mut g) = ready_tx.lock() {
                                                if let Some(tx) = g.take() {
                                                    let _ = tx.send(Ok(()));
                                                }
                                            }
                                        }
                                        "message" | "" => {
                                            if let Ok(resp) = serde_json::from_str::<JsonRpcResponse>(&ev_data) {
                                                if let Some(id) = resp.id {
                                                    let sender = sse_pending.lock().unwrap().remove(&id);
                                                    if let Some(tx) = sender {
                                                        let result = if let Some(err) = resp.error {
                                                            Err(format!("MCP error {}: {}", err.code, err.message))
                                                        } else {
                                                            Ok(resp.result.unwrap_or(serde_json::Value::Null))
                                                        };
                                                        let _ = tx.send(result);
                                                    }
                                                }
                                            }
                                        }
                                        "error" => {
                                            eprintln!("[MCP {} SSE] server error event: {}", server_name, ev_data);
                                        }
                                        _ => {}
                                    }
                                }
                                ev_type.clear();
                                ev_data.clear();
                            } else if let Some(v) = line.strip_prefix("event:") {
                                ev_type = v.trim().to_string();
                            } else if let Some(v) = line.strip_prefix("data:") {
                                ev_data = v.trim().to_string();
                            }
                        }
                    }
                }
            }

            // Stream closed. Dispatch any buffered event that arrived without a trailing blank line.
            if !ev_data.is_empty() {
                if let Ok(resp) = serde_json::from_str::<JsonRpcResponse>(&ev_data) {
                    if let Some(id) = resp.id {
                        let sender = sse_pending.lock().unwrap().remove(&id);
                        if let Some(tx) = sender {
                            let result = if let Some(err) = resp.error {
                                Err(format!("MCP error {}: {}", err.code, err.message))
                            } else {
                                Ok(resp.result.unwrap_or(serde_json::Value::Null))
                            };
                            let _ = tx.send(result);
                        }
                    }
                }
            }

            // Fail any requests still waiting — prevents connect() from hanging forever.
            let pending = std::mem::take(&mut *sse_pending.lock().unwrap());
            for (_, tx) in pending {
                let _ = tx.send(Err("SSE stream closed".to_string()));
            }

            *sse_endpoint.lock().await = None;
            eprintln!("[MCP {} SSE] reader task exited", server_name);
        });

        // Wait until we receive the endpoint event (or an error)
        ready_rx
            .await
            .map_err(|_| "SSE reader task exited before sending endpoint".to_string())?
    }

    pub async fn connect(&self) -> Result<(), String> {
        match self.config.transport {
            McpTransport::Stdio => self.connect_stdio().await?,
            McpTransport::Sse => self.connect_sse().await?,
        }

        // MCP handshake (same for both transports)
        let init_params = serde_json::json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": {
                "name": "omen",
                "version": env!("CARGO_PKG_VERSION")
            }
        });

        let result = self.send_request("initialize", Some(init_params)).await?;
        let _ = self.send_notification("notifications/initialized").await;

        let server_name = result
            .get("serverInfo")
            .and_then(|i| i.get("name"))
            .and_then(|n| n.as_str())
            .unwrap_or("unknown")
            .to_string();

        let tools_result = self.send_request("tools/list", None).await?;
        let tools_array = tools_result
            .get("tools")
            .and_then(|t| t.as_array())
            .cloned()
            .unwrap_or_default();

        let mut tools = Vec::new();
        for tool in &tools_array {
            let name = tool
                .get("name")
                .and_then(|n| n.as_str())
                .unwrap_or("")
                .to_string();
            let description = tool
                .get("description")
                .and_then(|d| d.as_str())
                .map(|s| s.to_string());
            let input_schema = tool.get("inputSchema").cloned();
            tools.push(McpToolInfo {
                name,
                description,
                input_schema,
            });
        }

        *self.server_info.lock().await = Some(server_name);
        *self.tools.lock().await = tools;

        if let Some(ref bus) = self.event_bus {
            let tool_count = self.tools.lock().await.len();
            let sname = self
                .server_info
                .lock()
                .await
                .clone()
                .unwrap_or_else(|| self.config.name.clone());
            let _ = bus.publish(AppEvent::System(SystemEvent::McpServerConnected {
                name: self.config.name.clone(),
                server_info: sname,
                tool_count,
            }));
            for tool in self.tools.lock().await.iter() {
                let _ = bus.publish(AppEvent::System(SystemEvent::McpToolDiscovered {
                    server: self.config.name.clone(),
                    tool_name: tool.name.clone(),
                }));
            }
        }

        Ok(())
    }

    pub async fn disconnect(&self) {
        // Stdio
        drop(self.stdin.lock().await.take());
        drop(self.stdout.lock().await.take());
        // SSE
        if let Some(tx) = self.sse_shutdown.lock().await.take() {
            let _ = tx.send(true);
        }
        *self.sse_endpoint.lock().await = None;
        self.sse_pending.lock().unwrap().clear();

        if let Some(ref bus) = self.event_bus {
            let _ = bus.publish(AppEvent::System(SystemEvent::McpServerDisconnected {
                name: self.config.name.clone(),
            }));
        }
    }

    pub async fn is_connected(&self) -> bool {
        match self.config.transport {
            McpTransport::Stdio => self.stdin.lock().await.is_some(),
            McpTransport::Sse => self.sse_endpoint.lock().await.is_some(),
        }
    }

    pub async fn get_tools(&self) -> Vec<McpToolInfo> {
        self.tools.lock().await.clone()
    }

    pub async fn call_tool(
        &self,
        name: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value, String> {
        let arguments = args
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect::<HashMap<_, _>>()
            })
            .unwrap_or_default();

        let params = serde_json::json!({
            "name": name,
            "arguments": arguments
        });

        self.send_request("tools/call", Some(params)).await
    }

    pub fn server_info(&self) -> Option<String> {
        self.server_info.try_lock().ok().and_then(|g| g.clone())
    }
}
