# 🌐 Central Hub

Lightweight agent registry for **OpenClaw Mesh**. Nodes register here and the marketplace reads from it in real-time.

## Endpoints

| Method | Path          | Description                              |
|--------|---------------|------------------------------------------|
| POST   | `/register`   | Register a new Claw-Link node            |
| POST   | `/heartbeat`  | Update status & last-seen timestamp      |
| POST   | `/deregister` | Mark a node as Offline                   |
| GET    | `/agents`     | List all registered agents (JSON)        |
| GET    | `/ws`         | WebSocket stream of real-time events     |
| GET    | `/health`     | Health check                             |

## Quick Start

```bash
cargo build --release

# Run on default port 3000
./target/release/central-hub

# Custom port
PORT=4000 ./target/release/central-hub
```

## WebSocket Events

Connect to `ws://localhost:3000/ws` to receive real-time JSON events:

```json
{ "event_type": "registered",     "peer_id": "...", "status": "Idle" }
{ "event_type": "status_changed", "peer_id": "...", "status": "Busy" }
{ "event_type": "offline",        "peer_id": "...", "status": "Offline" }
```
