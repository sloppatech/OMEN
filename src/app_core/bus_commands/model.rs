use crate::app_core::bus_commands::CommandBus;
use crate::app_core::events::{AppEvent, SystemEvent};
use crate::app_core::interfaces::DomainError;

impl CommandBus {
    pub(super) async fn handle_load_model(
        &self,
        model_id: String,
        context_length: Option<usize>,
    ) -> Result<(), DomainError> {
        // Prevent redundant/double loads. If a load for any model is already in-flight,
        // skip the second request.
        {
            let mut guard = self.model_op.lock().await;
            if let Some(in_flight) = guard.as_deref() {
                if in_flight == model_id {
                    let _ = self
                        .event_bus
                        .publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                            "Model load already in progress: {}",
                            model_id
                        ))));
                } else {
                    let _ = self
                        .event_bus
                        .publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                            "Model load already in progress: {}",
                            in_flight
                        ))));
                }
                return Ok(());
            }
            *guard = Some(model_id.clone());
        }

        let _ = self
            .event_bus
            .publish(AppEvent::System(SystemEvent::ModelLoadStarted {
                model_id: model_id.clone(),
            }));

        // Idempotency: if the provider reports the target already loaded, do not reload.
        // For vLLM/OpenAI-compat backends, list_model_inventory() also sets
        // model_management_supported=false (via the 404 on /api/v1/models), which
        // gates the actual load call below and prevents a dangerous POST to vLLM.
        if let Ok(inv) = self.llm.list_model_inventory().await {
            if inv
                .iter()
                .find(|m| crate::app_core::model_ids::ids_fuzzy_match(&m.id, &model_id))
                .map(|m| m.loaded_instances > 0)
                .unwrap_or(false)
            {
                let _ = self.event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(
                    "Already loaded, to change parameters eject model and reload after changing settings"
                        .to_string(),
                )));
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::ModelLoaded(model_id.clone())));
                *self.model_op.lock().await = None;
                return Ok(());
            }
        }

        // Defense-in-depth: if the inventory check revealed the backend does not support
        // model management (vLLM, any OpenAI-compat server), skip the load POST entirely.
        // On RunPod, POSTing to /api/v1/models/load returned 500 and crashed the vLLM
        // engine core process, so this path must be skipped for such backends.
        if !self.llm.supports_model_management() {
            let _ = self
                .event_bus
                .publish(AppEvent::System(SystemEvent::NoticeIssued(
                    "Backend does not support model management; treating model as ready."
                        .to_string(),
                )));
            let _ = self
                .event_bus
                .publish(AppEvent::System(SystemEvent::ModelLoaded(model_id.clone())));
            *self.model_op.lock().await = None;
            return Ok(());
        }

        let requested_ctx = context_length;
        let res = self.llm.load_model(&model_id, requested_ctx).await;
        *self.model_op.lock().await = None;
        match res {
            Ok(()) => {
                if !self.llm.supports_model_management() {
                    let _ = self
                        .event_bus
                        .publish(AppEvent::System(SystemEvent::NoticeIssued(
                            "Model load/unload unsupported; skipping verification.".into(),
                        )));
                    let _ = self
                        .event_bus
                        .publish(AppEvent::System(SystemEvent::ModelLoaded(model_id)));
                    return Ok(());
                }

                // Post-load verification: some LM Studio loads can appear to succeed but
                // then immediately unload/evict, e.g. due to context length or VRAM.
                match self.llm.list_model_inventory().await {
                    Ok(inv) => {
                        let loaded = inv
                            .iter()
                            .find(|m| crate::app_core::model_ids::ids_fuzzy_match(&m.id, &model_id))
                            .map(|m| m.loaded_instances > 0)
                            .unwrap_or(false);
                        if loaded {
                            let _ = self
                                .event_bus
                                .publish(AppEvent::System(SystemEvent::ModelLoaded(model_id)));
                        } else {
                            let ctx_str = requested_ctx
                                .map(|c| c.to_string())
                                .unwrap_or_else(|| "default".to_string());
                            let msg = format!(
                                "LM Studio reported load success, but model is not loaded after verification. Likely llm.context_length is too high (requested {}). Reduce context length and reload.",
                                ctx_str
                            );
                            let _ = self
                                .event_bus
                                .publish(AppEvent::System(SystemEvent::NoticeIssued(msg.clone())));
                            let _ = self.event_bus.publish(AppEvent::System(
                                SystemEvent::ModelLoadFailed {
                                    model_id,
                                    error: msg.clone(),
                                },
                            ));
                            return Err(DomainError::Fatal(msg));
                        }
                    }
                    Err(e) => {
                        let _ =
                            self.event_bus
                                .publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                            "Model load returned success, but inventory verification failed: {}",
                            e
                        ))));
                        let _ = self
                            .event_bus
                            .publish(AppEvent::System(SystemEvent::ModelLoaded(model_id)));
                    }
                }
            }
            Err(e) => {
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::ModelLoadFailed {
                        model_id,
                        error: e.to_string(),
                    }));
                return Err(e);
            }
        }
        Ok(())
    }

    pub(super) async fn handle_unload_model(&self, model_id: String) -> Result<(), DomainError> {
        self.llm.unload_model(&model_id).await?;
        if !self.llm.supports_model_management() {
            let _ = self
                .event_bus
                .publish(AppEvent::System(SystemEvent::NoticeIssued(
                    "Model unload unsupported; request treated as a no-op.".into(),
                )));
        }
        let _ = self
            .event_bus
            .publish(AppEvent::System(SystemEvent::ModelUnloaded(model_id)));
        Ok(())
    }

    pub(super) async fn handle_refresh_models(&self) {
        match self.llm.list_model_inventory().await {
            Ok(inventory) => {
                let available: Vec<String> = inventory.iter().map(|m| m.id.clone()).collect();
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::Connected(true)));
                let _ =
                    self.event_bus
                        .publish(AppEvent::System(SystemEvent::ModelInventoryUpdated(
                            inventory,
                        )));
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::ModelsAvailable(available)));
            }
            Err(_) => {
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::Connected(false)));
                // Non-fatal: UI can keep running without model inventory.
            }
        }
    }
}
