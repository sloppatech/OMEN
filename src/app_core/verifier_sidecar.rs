use crate::app_core::bus::EventBus;
use crate::app_core::events::{AppEvent, SystemEvent};
use crate::config::VerifierEndpoint;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub enum VerifierSidecarStatus {
    #[default]
    NotConfigured,
    Starting,
    Online {
        model: String,
    },
    Offline {
        reason: String,
    },
}

/// Manage the verifier sidecar for the lifetime of the task.
///
/// Two modes:
/// - `spawn_cmd` set: spawn the process, poll /health, monitor the child process.
/// - `spawn_cmd` absent: probe a pre-running endpoint, monitor by polling /health.
///
/// Emits `VerifierSidecarStarting`, `VerifierSidecarOnline`, or `VerifierSidecarOffline`
/// onto the event bus.
pub async fn run(endpoint: VerifierEndpoint, event_bus: Arc<EventBus>) {
    let url = format!("http://{}:{}/health", endpoint.host, endpoint.port);
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()
        .unwrap_or_default();

    let spawn_cmd = endpoint.spawn_cmd.clone();
    match spawn_cmd {
        Some(cmd) if !cmd.is_empty() => {
            run_managed(endpoint, event_bus, url, http, cmd).await;
        }
        _ => {
            run_probe_only(endpoint, event_bus, url, http).await;
        }
    }
}

const STARTUP_POLL_INTERVAL: Duration = Duration::from_millis(500);
const STARTUP_POLL_ATTEMPTS: u32 = 120;
const MONITOR_POLL_INTERVAL: Duration = Duration::from_secs(5);
const MONITOR_FAILURE_THRESHOLD: u32 = 3;

async fn probe_health(http: &reqwest::Client, url: &str) -> bool {
    http.get(url)
        .send()
        .await
        .map(|r| r.status().is_success())
        .unwrap_or(false)
}

fn publish_sidecar_output(event_bus: &EventBus, stream: &str, line: String) {
    let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOutput {
        stream: stream.to_string(),
        line,
    }));
}

fn spawn_output_forwarder(
    reader: impl tokio::io::AsyncRead + Unpin + Send + 'static,
    event_bus: Arc<EventBus>,
    stream: &'static str,
) {
    tokio::spawn(async move {
        let mut lines = BufReader::new(reader).lines();
        loop {
            match lines.next_line().await {
                Ok(Some(line)) => publish_sidecar_output(&event_bus, stream, line),
                Ok(None) | Err(_) => return,
            }
        }
    });
}

/// Spawn the server process, wait for /health, then monitor the child.
async fn run_managed(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
    cmd: Vec<String>,
) {
    let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarStarting));

    let mut child = match tokio::process::Command::new(&cmd[0])
        .args(&cmd[1..])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOffline {
                reason: format!("spawn failed: {}", e),
            }));
            return;
        }
    };

    if let Some(stdout) = child.stdout.take() {
        spawn_output_forwarder(stdout, event_bus.clone(), "stdout");
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_output_forwarder(stderr, event_bus.clone(), "stderr");
    }

    let ready = 'poll: {
        for _ in 0..STARTUP_POLL_ATTEMPTS {
            tokio::time::sleep(STARTUP_POLL_INTERVAL).await;
            if let Ok(Some(status)) = child.try_wait() {
                let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOffline {
                    reason: format!("process exited during startup ({})", status),
                }));
                return;
            }
            if probe_health(&http, &url).await {
                break 'poll true;
            }
        }
        false
    };

    if !ready {
        let _ = child.kill().await;
        let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOffline {
            reason: "health check timed out after 60s".to_string(),
        }));
        return;
    }

    let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOnline {
        model: endpoint.model.clone(),
    }));

    // Monitor: emit Offline if the process exits unexpectedly.
    loop {
        tokio::time::sleep(MONITOR_POLL_INTERVAL).await;
        match child.try_wait() {
            Ok(Some(status)) => {
                let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOffline {
                    reason: format!("exited unexpectedly ({})", status),
                }));
                return;
            }
            Ok(None) => {}
            Err(_) => return,
        }
    }
}

/// Probe a pre-running server (no spawn_cmd). Poll /health until reachable, then
/// monitor by re-polling every 5s. Handles the case where the user starts llama.cpp
/// manually before launching OMEN.
async fn run_probe_only(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
) {
    run_probe_only_with_timing(
        endpoint,
        event_bus,
        url,
        http,
        STARTUP_POLL_ATTEMPTS,
        STARTUP_POLL_INTERVAL,
        MONITOR_POLL_INTERVAL,
        MONITOR_FAILURE_THRESHOLD,
    )
    .await;
}

async fn run_probe_only_with_timing(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
    startup_attempts: u32,
    startup_poll_interval: Duration,
    monitor_poll_interval: Duration,
    failure_threshold: u32,
) {
    let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarStarting));

    let ready = wait_for_probe_ready(&http, &url, startup_attempts, startup_poll_interval).await;
    if ready {
        let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOnline {
            model: endpoint.model.clone(),
        }));
    } else {
        let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOffline {
            reason: "endpoint not reachable after 60s".to_string(),
        }));
    }

    monitor_probe_endpoint(
        endpoint,
        event_bus,
        url,
        http,
        ready,
        monitor_poll_interval,
        failure_threshold,
    )
    .await;
}

async fn wait_for_probe_ready(
    http: &reqwest::Client,
    url: &str,
    startup_attempts: u32,
    startup_poll_interval: Duration,
) -> bool {
    for _ in 0..startup_attempts {
        tokio::time::sleep(startup_poll_interval).await;
        if probe_health(http, url).await {
            return true;
        }
    }
    false
}

async fn monitor_probe_endpoint(
    endpoint: VerifierEndpoint,
    event_bus: Arc<EventBus>,
    url: String,
    http: reqwest::Client,
    online: bool,
    monitor_poll_interval: Duration,
    failure_threshold: u32,
) {
    let mut state = ProbeMonitorState {
        online,
        consecutive_failures: 0,
    };
    loop {
        tokio::time::sleep(monitor_poll_interval).await;
        match apply_probe_result(
            &mut state,
            probe_health(&http, &url).await,
            failure_threshold,
        ) {
            ProbeTransition::Online => {
                let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOnline {
                    model: endpoint.model.clone(),
                }));
            }
            ProbeTransition::Offline {
                consecutive_failures,
            } => {
                let _ = event_bus.publish(AppEvent::System(SystemEvent::VerifierSidecarOffline {
                    reason: format!(
                        "endpoint stopped responding ({} consecutive health check failures)",
                        consecutive_failures
                    ),
                }));
            }
            ProbeTransition::None => {}
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ProbeMonitorState {
    online: bool,
    consecutive_failures: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProbeTransition {
    None,
    Online,
    Offline { consecutive_failures: u32 },
}

fn apply_probe_result(
    state: &mut ProbeMonitorState,
    healthy: bool,
    failure_threshold: u32,
) -> ProbeTransition {
    if healthy {
        state.consecutive_failures = 0;
        if !state.online {
            state.online = true;
            return ProbeTransition::Online;
        }
        return ProbeTransition::None;
    }

    state.consecutive_failures += 1;
    if state.online && state.consecutive_failures >= failure_threshold {
        state.online = false;
        return ProbeTransition::Offline {
            consecutive_failures: state.consecutive_failures,
        };
    }
    ProbeTransition::None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_transient_failure_does_not_mark_probe_offline() {
        let mut state = ProbeMonitorState {
            online: true,
            consecutive_failures: 0,
        };

        assert_eq!(
            apply_probe_result(&mut state, false, 3),
            ProbeTransition::None
        );
        assert_eq!(
            state,
            ProbeMonitorState {
                online: true,
                consecutive_failures: 1,
            }
        );
        assert_eq!(
            apply_probe_result(&mut state, true, 3),
            ProbeTransition::None
        );
        assert_eq!(
            state,
            ProbeMonitorState {
                online: true,
                consecutive_failures: 0,
            }
        );
    }

    #[test]
    fn consecutive_failures_mark_probe_offline_and_later_recover() {
        let mut state = ProbeMonitorState {
            online: true,
            consecutive_failures: 0,
        };

        assert_eq!(
            apply_probe_result(&mut state, false, 3),
            ProbeTransition::None
        );
        assert_eq!(
            apply_probe_result(&mut state, false, 3),
            ProbeTransition::None
        );
        assert_eq!(
            apply_probe_result(&mut state, false, 3),
            ProbeTransition::Offline {
                consecutive_failures: 3,
            }
        );
        assert_eq!(
            state,
            ProbeMonitorState {
                online: false,
                consecutive_failures: 3,
            }
        );
        assert_eq!(
            apply_probe_result(&mut state, true, 3),
            ProbeTransition::Online
        );
        assert_eq!(
            state,
            ProbeMonitorState {
                online: true,
                consecutive_failures: 0,
            }
        );
    }
}
