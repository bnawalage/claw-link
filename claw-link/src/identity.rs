use anyhow::{Context, Result};
use ed25519_dalek::{SigningKey, VerifyingKey};
use libp2p::identity::{self, Keypair};
use rand::rngs::OsRng;
use std::fs;
use std::path::PathBuf;
use tracing::{info, warn};

/// Returns the path where the node identity keypair is stored.
fn identity_path() -> PathBuf {
    let home = dirs::home_dir().expect("Cannot find home directory");
    home.join(".claw").join("identity.key")
}

/// Load an existing ED25519 keypair from disk, or generate + persist a new one.
pub fn load_or_create_keypair() -> Result<Keypair> {
    let path = identity_path();

    if path.exists() {
        info!("Loading existing identity from {:?}", path);
        let bytes = fs::read(&path).context("Failed to read identity file")?;
        let kp = Keypair::from_protobuf_encoding(&bytes)
            .context("Failed to decode identity keypair")?;
        Ok(kp)
    } else {
        warn!("No identity found — generating fresh ED25519 keypair");
        let kp = Keypair::generate_ed25519();

        // Ensure ~/.claw/ directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("Failed to create ~/.claw directory")?;
        }

        let encoded = kp
            .to_protobuf_encoding()
            .context("Failed to encode identity keypair")?;
        fs::write(&path, &encoded).context("Failed to persist identity keypair")?;

        info!("New identity persisted at {:?}", path);
        Ok(kp)
    }
}

/// Derive a human-readable `.claw` address from a peer ID.
pub fn peer_id_to_claw_addr(peer_id: &libp2p::PeerId) -> String {
    let id_str = peer_id.to_base58();
    // Take first 12 chars of the base58-encoded peer ID as a short handle
    let short = &id_str[..id_str.len().min(12)];
    format!("{}.claw", short)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let kp = Keypair::generate_ed25519();
        let encoded = kp.to_protobuf_encoding().unwrap();
        let decoded = Keypair::from_protobuf_encoding(&encoded).unwrap();
        assert_eq!(kp.public(), decoded.public());
    }

    #[test]
    fn test_claw_addr_format() {
        let kp = Keypair::generate_ed25519();
        let peer_id = libp2p::PeerId::from_public_key(&kp.public());
        let addr = peer_id_to_claw_addr(&peer_id);
        assert!(addr.ends_with(".claw"));
        assert!(addr.len() > 5);
    }
}
