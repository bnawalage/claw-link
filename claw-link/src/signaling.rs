use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time;
use tracing::{error, info};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentRegistration {
    pub peer_id: String,
    pub claw_addr: String,
    pub listen_addr: String,
    pub skills: Vec<String>,
    pub status: AgentStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub enum AgentStatus {
    Idle,
    Busy,
    Offline,
}

/// Signaling client that communicates with the Central Hub.
pub struct SignalingClient {
    http: Client,
    hub_url: String,
    registration: AgentRegistration,
}

impl SignalingClient {
    pub fn new(hub_url: String, registration: AgentRegistration) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to build HTTP client");
        Self {
            http,
            hub_url,
            registration,
        }
    }

    /// Register this node with the Central Hub.
    pub async fn register(&self) -> Result<()> {
        let url = format!("{}/register", self.hub_url);
        info!("Registering with hub at {}", url);
        let resp = self
            .http
            .post(&url)
            .json(&self.registration)
            .send()
            .await?;
        info!("Hub registration response: {}", resp.status());
        Ok(())
    }

    /// Send a heartbeat to the Central Hub every `interval_secs` seconds.
    /// This runs indefinitely and should be spawned as a background task.
    pub async fn run_heartbeat_loop(&self, interval_secs: u64) {
        let mut interval = time::interval(Duration::from_secs(interval_secs));
        loop {
            interval.tick().await;
            if let Err(e) = self.send_heartbeat().await {
                error!("Heartbeat failed: {}", e);
            }
        }
    }

    async fn send_heartbeat(&self) -> Result<()> {
        let url = format!("{}/heartbeat", self.hub_url);
        let payload = serde_json::json!({
            "peer_id": self.registration.peer_id,
            "status": self.registration.status,
        });
        self.http.post(&url).json(&payload).send().await?;
        info!("Heartbeat sent for {}", self.registration.peer_id);
        Ok(())
    }

    /// Notify the hub that this node is going offline.
    pub async fn deregister(&self) -> Result<()> {
        let url = format!("{}/deregister", self.hub_url);
        let payload = serde_json::json!({
            "peer_id": self.registration.peer_id
        });
        self.http.post(&url).json(&payload).send().await?;
        info!("Deregistered from hub");
        Ok(())
    }
}
