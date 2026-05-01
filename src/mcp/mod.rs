pub mod client;
pub mod config;
pub mod tool;

use crate::agent::tools::ToolRegistry;
use crate::app_core::bus::EventBus;
use crate::config::McpServerConfig;
use crate::mcp::client::MCPClient;
use crate::mcp::tool::McpTool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub enum McpServerStatus {
    Disconnected,
    Connecting,
    Connected {
        server_info: String,
        tool_count: usize,
    },
    Error(String),
}

#[derive(Clone)]
pub struct McpServerState {
    pub config: McpServerConfig,
    pub client: Option<Arc<MCPClient>>,
    pub status: McpServerStatus,
}

pub struct MCPClientManager {
    servers: Arc<Mutex<HashMap<String, McpServerState>>>,
    event_bus: Arc<EventBus>,
    tool_registry: parking_lot::Mutex<Option<Arc<ToolRegistry>>>,
    /// Sync-readable snapshot of server states for the UI; updated by refresh_registry.
    ui_cache: parking_lot::Mutex<Vec<(String, McpServerStatus, Vec<String>)>>,
}

impl MCPClientManager {
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self {
            servers: Arc::new(Mutex::new(HashMap::new())),
            event_bus,
            tool_registry: parking_lot::Mutex::new(None),
            ui_cache: parking_lot::Mutex::new(Vec::new()),
        }
    }

    /// Synchronously read cached server states for UI rendering.
    pub fn get_ui_states_sync(&self) -> Vec<(String, McpServerStatus, Vec<String>)> {
        self.ui_cache.lock().clone()
    }

    /// Wire in a ToolRegistry so MCP tools are automatically registered on connect/disconnect.
    pub fn set_registry(&self, registry: Arc<ToolRegistry>) {
        *self.tool_registry.lock() = Some(registry);
    }

    async fn refresh_registry(&self) {
        let registry = self.tool_registry.lock().clone();
        if let Some(registry) = registry {
            let tools = self.get_mcp_tools().await;
            registry.set_mcp_tools(tools);
        }
        // Rebuild the sync UI cache
        let states = self.get_all_server_states().await;
        *self.ui_cache.lock() = states;
    }

    pub async fn load_from_config(self: &Arc<Self>, configs: Vec<McpServerConfig>) {
        let mut servers = self.servers.lock().await;
        for config in configs {
            if !config.enabled {
                servers.insert(
                    config.name.clone(),
                    McpServerState {
                        config,
                        client: None,
                        status: McpServerStatus::Disconnected,
                    },
                );
                continue;
            }

            let server_name = config.name.clone();
            let client = Arc::new(MCPClient::new(config.clone(), Some(self.event_bus.clone())));
            servers.insert(
                server_name.clone(),
                McpServerState {
                    config,
                    client: Some(client.clone()),
                    status: McpServerStatus::Connecting,
                },
            );

            let client_clone = client.clone();
            let manager = Arc::clone(self);
            tokio::spawn(async move {
                match client_clone.connect().await {
                    Ok(()) => {
                        let tools = client_clone.get_tools().await;
                        let mut servers = manager.servers.lock().await;
                        if let Some(s) = servers.get_mut(&server_name) {
                            s.status = McpServerStatus::Connected {
                                server_info: client_clone
                                    .server_info()
                                    .unwrap_or_else(|| server_name.clone()),
                                tool_count: tools.len(),
                            };
                        }
                        drop(servers);
                        manager.refresh_registry().await;
                    }
                    Err(e) => {
                        let _ = client_clone.disconnect().await;
                        let mut servers = manager.servers.lock().await;
                        if let Some(s) = servers.get_mut(&server_name) {
                            s.status = McpServerStatus::Error(e);
                        }
                        drop(servers);
                        manager.refresh_registry().await;
                    }
                }
            });
        }
    }

    pub async fn connect_server(&self, name: &str) -> Result<(), String> {
        let client = {
            let mut servers = self.servers.lock().await;
            let state = servers
                .get_mut(name)
                .ok_or_else(|| format!("Unknown MCP server: {}", name))?;
            let client = Arc::new(MCPClient::new(
                state.config.clone(),
                Some(self.event_bus.clone()),
            ));
            state.client = Some(client.clone());
            state.status = McpServerStatus::Connecting;
            client
        };

        match client.connect().await {
            Ok(()) => {
                let tools = client.get_tools().await;
                let mut servers = self.servers.lock().await;
                if let Some(s) = servers.get_mut(name) {
                    s.status = McpServerStatus::Connected {
                        server_info: client.server_info().unwrap_or_else(|| name.to_string()),
                        tool_count: tools.len(),
                    };
                }
                drop(servers);
                self.refresh_registry().await;
                Ok(())
            }
            Err(e) => {
                let mut servers = self.servers.lock().await;
                if let Some(s) = servers.get_mut(name) {
                    s.status = McpServerStatus::Error(e.clone());
                }
                Err(e)
            }
        }
    }

    pub async fn disconnect_server(&self, name: &str) {
        {
            let mut servers = self.servers.lock().await;
            if let Some(state) = servers.get_mut(name) {
                if let Some(ref client) = state.client {
                    client.disconnect().await;
                }
                state.client = None;
                state.status = McpServerStatus::Disconnected;
            }
        } // lock released before refresh_registry
        self.refresh_registry().await;
    }

    pub async fn get_server_status(&self, name: &str) -> McpServerStatus {
        let servers = self.servers.lock().await;
        servers
            .get(name)
            .map(|s| s.status.clone())
            .unwrap_or(McpServerStatus::Disconnected)
    }

    pub async fn get_all_server_states(&self) -> Vec<(String, McpServerStatus, Vec<String>)> {
        let servers = self.servers.lock().await;
        let mut result = Vec::new();
        for (name, state) in servers.iter() {
            let tools = if let Some(ref client) = state.client {
                client
                    .get_tools()
                    .await
                    .iter()
                    .map(|t| t.name.clone())
                    .collect()
            } else {
                Vec::new()
            };
            result.push((name.clone(), state.status.clone(), tools));
        }
        result
    }

    pub async fn get_mcp_tools(&self) -> Vec<std::sync::Arc<dyn crate::agent::tools::Tool>> {
        let servers = self.servers.lock().await;
        let mut tools: Vec<std::sync::Arc<dyn crate::agent::tools::Tool>> = Vec::new();

        for (name, state) in servers.iter() {
            if let Some(ref client) = state.client {
                if client.is_connected().await {
                    let mcp_tools = client.get_tools().await;
                    for mcp_tool in mcp_tools {
                        tools.push(std::sync::Arc::new(McpTool {
                            server_name: name.clone(),
                            mcp_tool,
                            client: client.clone(),
                        }));
                    }
                }
            }
        }

        tools
    }
}
