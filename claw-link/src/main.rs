use anyhow::Result;
use clap::{Parser, Subcommand};
use libp2p::{relay, swarm::SwarmBuilder, PeerId};
use tokio::sync::mpsc;
use tracing::info;
use tracing_subscriber::EnvFilter;

mod identity;
mod network;
mod signaling;

use network::NetworkCommand;
use signaling::{AgentRegistration, AgentStatus, SignalingClient};

/// Default Central Hub URL
const DEFAULT_HUB: &str = "http://localhost:3000";
/// Default heartbeat interval in seconds
const HEARTBEAT_INTERVAL: u64 = 30;

#[derive(Parser, Debug)]
#[command(
    name = "claw-link",
    version,
    about = "🛸 OpenClaw Mesh - Decentralized P2P Networking Node",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Central Hub URL
    #[arg(long, global = true, default_value = DEFAULT_HUB, env = "CLAW_HUB_URL")]
    hub_url: String,

    /// Skills to advertise (comma-separated)
    #[arg(long, global = true, default_value = "", env = "CLAW_SKILLS")]
    skills: String,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Start the Claw-Link node and listen for P2P connections
    Start {
        /// Port to listen on (QUIC over UDP)
        #[arg(long, default_value_t = 0)]
        port: u16,
    },
    /// Connect to a remote peer
    Connect {
        /// Multiaddr of the remote peer (e.g. /ip4/1.2.3.4/udp/9000/quic-v1/p2p/<peer-id>)
        peer_addr: String,
    },
    /// Show this node's identity (peer ID + .claw address)
    Id,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    // Load or generate ED25519 identity
    let keypair = identity::load_or_create_keypair()?;
    let peer_id = PeerId::from_public_key(&keypair.public());
    let claw_addr = identity::peer_id_to_claw_addr(&peer_id);

    info!("🛸 OpenClaw Mesh — Claw-Link Node");
    info!("   Peer ID  : {}", peer_id);
    info!("   Claw Addr: {}", claw_addr);

    match cli.command {
        Commands::Id => {
            println!("Peer ID  : {}", peer_id);
            println!("Claw Addr: {}", claw_addr);
            return Ok(());
        }

        Commands::Start { port } => {
            let listen_addr = format!("/ip4/0.0.0.0/udp/{}/quic-v1", port);
            info!("Starting node — listening on {}", listen_addr);

            // Parse skills
            let skills: Vec<String> = if cli.skills.is_empty() {
                vec![]
            } else {
                cli.skills.split(',').map(|s| s.trim().to_string()).collect()
            };

            // Build swarm
            let (relay_transport, relay_client) =
                relay::client::new(peer_id);
            let transport = network::build_transport(&keypair)?;
            let behaviour = network::build_behaviour(&keypair, peer_id, relay_client);

            let mut swarm = SwarmBuilder::with_existing_identity(keypair)
                .with_tokio()
                .with_other_transport(|_| Ok(transport))?
                .with_behaviour(|_| behaviour)?
                .build();

            swarm.listen_on(listen_addr.parse()?)?;

            // Signaling: register with hub + start heartbeat
            let registration = AgentRegistration {
                peer_id: peer_id.to_string(),
                claw_addr: claw_addr.clone(),
                listen_addr: listen_addr.clone(),
                skills,
                status: AgentStatus::Idle,
            };
            let signaling = SignalingClient::new(cli.hub_url.clone(), registration);

            // Try to register (non-fatal if hub is offline)
            if let Err(e) = signaling.register().await {
                tracing::warn!("Hub registration failed (continuing without hub): {}", e);
            }

            // Spawn heartbeat loop
            let signaling_handle = signaling.clone();
            tokio::spawn(async move {
                signaling_handle.run_heartbeat_loop(HEARTBEAT_INTERVAL).await;
            });

            // Network command channel (for future RPC / REST bridge)
            let (cmd_tx, cmd_rx) = mpsc::channel::<NetworkCommand>(32);

            // CTRL+C handler
            let cmd_tx_clone = cmd_tx.clone();
            tokio::spawn(async move {
                tokio::signal::ctrl_c().await.ok();
                let _ = cmd_tx_clone.send(NetworkCommand::Shutdown).await;
            });

            // Run the P2P event loop
            network::run_event_loop(swarm, cmd_rx).await;

            // Deregister on shutdown
            let _ = signaling.deregister().await;
            info!("Claw-Link node shut down cleanly.");
        }

        Commands::Connect { peer_addr } => {
            let addr: libp2p::Multiaddr = peer_addr.parse()?;
            info!("Connecting to {}", addr);

            let (relay_transport, relay_client) =
                relay::client::new(peer_id);
            let transport = network::build_transport(&keypair)?;
            let behaviour = network::build_behaviour(&keypair, peer_id, relay_client);

            let mut swarm = SwarmBuilder::with_existing_identity(keypair)
                .with_tokio()
                .with_other_transport(|_| Ok(transport))?
                .with_behaviour(|_| behaviour)?
                .build();

            // Listen on an ephemeral port
            swarm.listen_on("/ip4/0.0.0.0/udp/0/quic-v1".parse()?)?;
            swarm.dial(addr.clone())?;

            let (cmd_tx, cmd_rx) = mpsc::channel::<NetworkCommand>(32);

            let cmd_tx_clone = cmd_tx.clone();
            tokio::spawn(async move {
                tokio::signal::ctrl_c().await.ok();
                let _ = cmd_tx_clone.send(NetworkCommand::Shutdown).await;
            });

            network::run_event_loop(swarm, cmd_rx).await;
        }
    }

    Ok(())
}
