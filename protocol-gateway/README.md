# ⚙️ Protocol Gateway

FastAPI service for **OpenClaw Mesh**. Bridges local AI tools into the mesh via MCP, routes `claw://` URI requests to Claw-Link nodes, and gates API usage with the **Bot Bank**.

## Quick Start

```bash
# Install dependencies
pip install -e ".[dev]"

# Run with auto-reload (development)
uvicorn app.main:app --reload --port 8000

# Or with environment overrides
CLAW_HUB_URL=http://localhost:3000 \
CLAW_LINK_URL=http://localhost:8080 \
BOT_BANK_CREDITS=200 \
uvicorn app.main:app --reload
```

## Key Endpoints

| Method | Path                | Description                                      |
|--------|---------------------|--------------------------------------------------|
| GET    | `/mcp/tools`        | List available MCP tools                         |
| GET    | `/mcp/tools/{name}` | Get a specific MCP tool definition               |
| POST   | `/route`            | Route a `claw://` URI to a remote agent          |
| GET    | `/agents`           | Proxy to hub agent list                          |
| POST   | `/bank/issue`       | Issue credits to an agent                        |
| GET    | `/bank/status`      | View all Bot Bank balances                       |
| GET    | `/bank/{agent_id}`  | Check a specific agent's credits                 |
| DELETE | `/bank/{agent_id}`  | Revoke an agent's credit account                 |
| GET    | `/health`           | Health check                                     |

## Bot Bank

The Bot Bank protects hardware owners from runaway agent costs:
- Each agent session gets a fixed credit budget (default: 100 credits)
- Each `POST /route` deducts 1 credit (configurable via `CREDIT_COST`)
- When credits hit 0, the gateway returns HTTP 429 — the agent is terminated

```bash
# Issue 50 credits to "my-bot"
curl -X POST http://localhost:8000/bank/issue \
  -H 'Content-Type: application/json' \
  -d '{"agent_id": "my-bot", "credits": 50}'

# Check balance
curl http://localhost:8000/bank/my-bot
```

## Environment Variables

| Variable           | Default                    | Description              |
|-------------------|----------------------------|--------------------------|
| `CLAW_HUB_URL`    | `http://localhost:3000`    | Central Hub URL          |
| `CLAW_LINK_URL`   | `http://localhost:8080`    | Claw-Link HTTP bridge    |
| `BOT_BANK_CREDITS`| `100`                      | Default credits per agent|
| `CREDIT_COST`     | `1.0`                      | Cost per routed request  |
