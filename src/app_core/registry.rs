#[allow(dead_code)]
use crate::agent::tools::ToolRegistry;
use crate::app_core::bus::EventBus;
use crate::app_core::bus_commands::CommandBus;
use crate::app_core::interfaces::{HealthLogRepo, Indexer, LlmProvider, StorageRepo};
use crate::config::{Config, SecurityConfig};
use std::sync::Arc;

pub struct CapabilityRegistry {
    pub llm: Arc<dyn LlmProvider>,
    pub storage: Arc<dyn StorageRepo>,
    pub indexer: Arc<dyn Indexer>,
    pub tools: Arc<ToolRegistry>,
    pub health_logs: Arc<dyn HealthLogRepo>,
    pub event_bus: Arc<EventBus>,
    pub command_bus: Arc<CommandBus>,
}

impl CapabilityRegistry {
    pub fn builder(event_bus: Arc<EventBus>) -> RegistryBuilder {
        RegistryBuilder {
            event_bus,
            llm: None,
            storage: None,
            indexer: None,
            tools: None,
            health_logs: None,
            security: None,
            config: None,
        }
    }
}

pub struct RegistryBuilder {
    event_bus: Arc<EventBus>,
    llm: Option<Arc<dyn LlmProvider>>,
    storage: Option<Arc<dyn StorageRepo>>,
    indexer: Option<Arc<dyn Indexer>>,
    tools: Option<Arc<ToolRegistry>>,
    health_logs: Option<Arc<dyn HealthLogRepo>>,
    security: Option<SecurityConfig>,
    config: Option<Config>,
}

impl RegistryBuilder {
    pub fn llm(mut self, llm: Arc<dyn LlmProvider>) -> Self {
        self.llm = Some(llm);
        self
    }

    pub fn storage(mut self, storage: Arc<dyn StorageRepo>) -> Self {
        self.storage = Some(storage);
        self
    }

    pub fn indexer(mut self, indexer: Arc<dyn Indexer>) -> Self {
        self.indexer = Some(indexer);
        self
    }

    pub fn tools(mut self, tools: Arc<ToolRegistry>) -> Self {
        self.tools = Some(tools);
        self
    }

    pub fn health_logs(mut self, health_logs: Arc<dyn HealthLogRepo>) -> Self {
        self.health_logs = Some(health_logs);
        self
    }

    pub fn security(mut self, security: SecurityConfig) -> Self {
        self.security = Some(security);
        self
    }

    pub fn config(mut self, config: Config) -> Self {
        self.config = Some(config);
        self
    }

    pub fn build(self) -> CapabilityRegistry {
        let llm = self.llm.expect("LlmProvider is required");
        let storage = self.storage.expect("StorageRepo is required");
        let indexer = self.indexer.expect("Indexer is required");
        let tools = self.tools.expect("ToolRegistry is required");
        let health_logs = self.health_logs.expect("HealthLogRepo is required");
        let security = self.security.expect("SecurityConfig is required");
        let config = self.config.expect("Config is required");
        let event_bus = self.event_bus;
        let command_bus = Arc::new(CommandBus::new(
            llm.clone(),
            storage.clone(),
            indexer.clone(),
            tools.clone(),
            health_logs.clone(),
            security,
            config,
            event_bus.clone(),
        ));
        CapabilityRegistry {
            llm,
            storage,
            indexer,
            tools,
            health_logs,
            event_bus,
            command_bus,
        }
    }
}
