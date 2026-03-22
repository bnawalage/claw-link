use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::StatusCode,
    response::{IntoResponse, Json},
    routing::{get, post},
    Router,
};
use chrono::{DateTime, Utc};
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::broadcast;
use tower_http::cors::CorsLayer;
use tracing::{info, warn};

// ─── Data Models ────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AgentEntry {
    pub peer_id: String,
    pub claw_addr: String,
    pub listen_addr: String,
    pub skills: Vec<String>,
    pub status: AgentStatus,
    pub registered_at: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub enum AgentStatus {
    Idle,
    Busy,
    Offline,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RegisterPayload {
    pub peer_id: String,
    pub claw_addr: String,
    pub listen_addr: String,
    pub skills: Vec<String>,
    pub status: AgentStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HeartbeatPayload {
    pub peer_id: String,
    pub status: AgentStatus,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeregisterPayload {
    pub peer_id: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WsEvent {
    pub event_type: String,
    pub peer_id: String,
    pub status: Option<AgentStatus>,
}

// ─── App State ───────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AppState {
    pub agents: Arc<DashMap<String, AgentEntry>>,
    pub ws_tx: broadcast::Sender<String>,
}

// ─── Handlers ────────────────────────────────────────────────────────────────

/// POST /register — register a new agent or update existing one
async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> impl IntoResponse {
    let now = Utc::now();
    let entry = AgentEntry {
        peer_id: payload.peer_id.clone(),
        claw_addr: payload.claw_addr,
        listen_addr: payload.listen_addr,
        skills: payload.skills,
        status: payload.status.clone(),
        registered_at: now,
        last_seen: now,
    };

    info!("Registering agent: {} ({})", entry.peer_id, entry.claw_addr);
    state.agents.insert(payload.peer_id.clone(), entry.clone());

    // Broadcast event
    let event = serde_json::to_string(&WsEvent {
        event_type: "registered".to_string(),
        peer_id: payload.peer_id,
        status: Some(payload.status),
    })
    .unwrap_or_default();
    let _ = state.ws_tx.send(event);

    Json(serde_json::json!({"ok": true}))
}

/// POST /heartbeat — update agent status + last_seen
async fn heartbeat_handler(
    State(state): State<AppState>,
    Json(payload): Json<HeartbeatPayload>,
) -> impl IntoResponse {
    if let Some(mut agent) = state.agents.get_mut(&payload.peer_id) {
        agent.last_seen = Utc::now();
        let new_status = payload.status.clone();
        if agent.status != new_status {
            agent.status = new_status.clone();
            let event = serde_json::to_string(&WsEvent {
                event_type: "status_changed".to_string(),
                peer_id: payload.peer_id.clone(),
                status: Some(new_status),
            })
            .unwrap_or_default();
            let _ = state.ws_tx.send(event);
        }
        Json(serde_json::json!({"ok": true})).into_response()
    } else {
        warn!("Heartbeat from unknown peer: {}", payload.peer_id);
        (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "unknown peer"}))).into_response()
    }
}

/// POST /deregister — mark agent as offline
async fn deregister_handler(
    State(state): State<AppState>,
    Json(payload): Json<DeregisterPayload>,
) -> impl IntoResponse {
    if let Some(mut agent) = state.agents.get_mut(&payload.peer_id) {
        agent.status = AgentStatus::Offline;
        agent.last_seen = Utc::now();
    }
    let event = serde_json::to_string(&WsEvent {
        event_type: "offline".to_string(),
        peer_id: payload.peer_id,
        status: Some(AgentStatus::Offline),
    })
    .unwrap_or_default();
    let _ = state.ws_tx.send(event);
    Json(serde_json::json!({"ok": true}))
}

/// GET /agents — list all registered agents
async fn agents_handler(State(state): State<AppState>) -> impl IntoResponse {
    let agents: Vec<AgentEntry> = state
        .agents
        .iter()
        .map(|e| e.value().clone())
        .collect();
    Json(agents)
}

/// GET /ws — WebSocket endpoint for real-time events
async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state.ws_tx.subscribe()))
}

async fn handle_ws(mut socket: WebSocket, mut rx: broadcast::Receiver<String>) {
    loop {
        match rx.recv().await {
            Ok(msg) => {
                if socket.send(Message::Text(msg.into())).await.is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

/// GET /health — health check
async fn health_handler() -> impl IntoResponse {
    Json(serde_json::json!({"status": "ok", "service": "central-hub"}))
}

// ─── Main ────────────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let (ws_tx, _) = broadcast::channel::<String>(256);
    let state = AppState {
        agents: Arc::new(DashMap::new()),
        ws_tx,
    };

    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/register", post(register_handler))
        .route("/heartbeat", post(heartbeat_handler))
        .route("/deregister", post(deregister_handler))
        .route("/agents", get(agents_handler))
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = format!("0.0.0.0:{}", port);
    info!("🌐 Central Hub listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_status_serialization() {
        let s = serde_json::to_string(&AgentStatus::Idle).unwrap();
        assert_eq!(s, "\"Idle\"");
        let d: AgentStatus = serde_json::from_str("\"Busy\"").unwrap();
        assert_eq!(d, AgentStatus::Busy);
    }
}
