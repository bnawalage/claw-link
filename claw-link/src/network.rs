use anyhow::Result;
use libp2p::{
    core::muxing::StreamMuxerBox,
    identify, kad,
    noise,
    quic,
    relay,
    swarm::{NetworkBehaviour, SwarmEvent},
    PeerId, Swarm, Transport,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

/// Messages that can be sent over the P2P stream.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ClawMessage {
    pub from: String,
    pub to: String,
    pub payload: String,
    pub msg_type: MessageType,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    TaskRequest,
    TaskResponse,
    Ping,
    Pong,
}

/// Combined libp2p network behaviour for OpenClaw Mesh.
#[derive(NetworkBehaviour)]
pub struct ClawBehaviour {
    /// Kademlia DHT for peer discovery
    pub kademlia: kad::Behaviour<kad::store::MemoryStore>,
    /// Peer identification (exchange listen addrs + protocol info)
    pub identify: identify::Behaviour,
    /// Auto-relay for NAT traversal
    pub relay_client: relay::client::Behaviour,
}

/// Build a QUIC transport with Noise authentication.
pub fn build_transport(
    keypair: &libp2p::identity::Keypair,
) -> Result<libp2p::core::transport::Boxed<(PeerId, StreamMuxerBox)>> {
    let quic_config = quic::Config::new(keypair);
    let quic_transport = quic::tokio::Transport::new(quic_config)
        .map(|(peer_id, muxer), _| (peer_id, StreamMuxerBox::new(muxer)));
    Ok(quic_transport.boxed())
}

/// Build the combined network behaviour.
pub fn build_behaviour(
    keypair: &libp2p::identity::Keypair,
    peer_id: PeerId,
    relay_client: relay::client::Behaviour,
) -> ClawBehaviour {
    // Kademlia DHT
    let kademlia = kad::Behaviour::new(
        peer_id,
        kad::store::MemoryStore::new(peer_id),
    );

    // Identify protocol
    let identify = identify::Behaviour::new(identify::Config::new(
        "/openclaw/1.0.0".to_string(),
        keypair.public(),
    ));

    ClawBehaviour {
        kademlia,
        identify,
        relay_client,
    }
}

/// Event loop: process swarm events.
pub async fn run_event_loop(
    mut swarm: Swarm<ClawBehaviour>,
    mut cmd_rx: mpsc::Receiver<NetworkCommand>,
) {
    loop {
        tokio::select! {
            event = swarm.next() => {
                match event {
                    Some(SwarmEvent::NewListenAddr { address, .. }) => {
                        info!("🛸 Claw-Link listening on: {}", address);
                    }
                    Some(SwarmEvent::ConnectionEstablished { peer_id, .. }) => {
                        info!("✅ Connected to peer: {}", peer_id);
                    }
                    Some(SwarmEvent::ConnectionClosed { peer_id, cause, .. }) => {
                        info!("❌ Disconnected from peer: {} (cause: {:?})", peer_id, cause);
                    }
                    Some(SwarmEvent::Behaviour(event)) => {
                        debug!("Behaviour event: {:?}", event);
                    }
                    Some(other) => {
                        debug!("Swarm event: {:?}", other);
                    }
                    None => break,
                }
            }
            cmd = cmd_rx.recv() => {
                match cmd {
                    Some(NetworkCommand::Connect(addr)) => {
                        info!("Dialing {}", addr);
                        if let Err(e) = swarm.dial(addr) {
                            error!("Dial error: {}", e);
                        }
                    }
                    Some(NetworkCommand::Shutdown) | None => {
                        info!("Shutting down network layer");
                        break;
                    }
                }
            }
        }
    }
}

/// Commands that can be sent to the network event loop.
#[derive(Debug)]
pub enum NetworkCommand {
    Connect(libp2p::Multiaddr),
    Shutdown,
}

// Required for the select! loop
use futures::StreamExt;
