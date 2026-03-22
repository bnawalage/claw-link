"""
OpenClaw Mesh — Protocol Gateway
FastAPI app: MCP tool listing, claw:// routing, and Bot Bank middleware.
"""

from __future__ import annotations

import os
from typing import Any, Dict, List, Optional

import httpx
from fastapi import FastAPI, HTTPException, Request, Header
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import JSONResponse
from pydantic import BaseModel, Field

from .bot_bank import BotBank, CreditExhausted

# ─── Configuration ────────────────────────────────────────────────────────────

CLAW_LINK_URL = os.getenv("CLAW_LINK_URL", "http://localhost:8080")
HUB_URL = os.getenv("CLAW_HUB_URL", "http://localhost:3000")
DEFAULT_CREDITS = float(os.getenv("BOT_BANK_CREDITS", "100"))
CREDIT_COST_PER_REQUEST = float(os.getenv("CREDIT_COST", "1.0"))

# ─── App ─────────────────────────────────────────────────────────────────────

app = FastAPI(
    title="OpenClaw Protocol Gateway",
    description="MCP server + claw:// URI router + Bot Bank credit-gating",
    version="0.1.0",
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["*"],
    allow_headers=["*"],
)

# Shared Bot Bank instance
bot_bank = BotBank(default_credits=DEFAULT_CREDITS)

# ─── Models ───────────────────────────────────────────────────────────────────


class ToolDefinition(BaseModel):
    name: str
    description: str
    parameters: Dict[str, Any] = Field(default_factory=dict)


class ClawRouteRequest(BaseModel):
    """Represents a claw:// URI routing request."""
    uri: str = Field(..., example="claw://agent-abc/summarize")
    payload: Dict[str, Any] = Field(default_factory=dict)
    agent_id: str = Field(..., description="Caller agent ID for credit tracking")
    credits_override: Optional[float] = Field(
        None, description="Override credit budget for this session"
    )


class IssueCreditRequest(BaseModel):
    agent_id: str
    credits: Optional[float] = None


class CreditStatusResponse(BaseModel):
    accounts: Dict[str, dict]


# ─── MCP Tool Registry ────────────────────────────────────────────────────────

# Built-in tools exposed via MCP to remote agents
BUILTIN_TOOLS: List[ToolDefinition] = [
    ToolDefinition(
        name="route_task",
        description="Route a task to a remote OpenClaw agent via claw:// URI",
        parameters={
            "type": "object",
            "properties": {
                "uri": {"type": "string", "description": "claw:// URI of target agent"},
                "payload": {"type": "object", "description": "Task payload"},
            },
            "required": ["uri", "payload"],
        },
    ),
    ToolDefinition(
        name="list_agents",
        description="List all currently registered OpenClaw agents from the hub",
        parameters={"type": "object", "properties": {}},
    ),
    ToolDefinition(
        name="check_credits",
        description="Check remaining Bot Bank credits for an agent",
        parameters={
            "type": "object",
            "properties": {
                "agent_id": {"type": "string"},
            },
            "required": ["agent_id"],
        },
    ),
]


@app.get("/mcp/tools", response_model=List[ToolDefinition], tags=["MCP"])
async def list_mcp_tools():
    """List all MCP tools exposed by this gateway."""
    return BUILTIN_TOOLS


@app.get("/mcp/tools/{tool_name}", response_model=ToolDefinition, tags=["MCP"])
async def get_mcp_tool(tool_name: str):
    """Get a specific MCP tool definition."""
    for tool in BUILTIN_TOOLS:
        if tool.name == tool_name:
            return tool
    raise HTTPException(status_code=404, detail=f"Tool '{tool_name}' not found")


# ─── claw:// Routing ──────────────────────────────────────────────────────────


def parse_claw_uri(uri: str) -> tuple[str, str]:
    """
    Parse a claw:// URI into (agent_id, task).
    Example: claw://agent-abc/summarize → ('agent-abc', 'summarize')
    """
    if not uri.startswith("claw://"):
        raise ValueError(f"Invalid claw:// URI: {uri}")
    remainder = uri[len("claw://"):]
    parts = remainder.split("/", 1)
    agent_id = parts[0]
    task = parts[1] if len(parts) > 1 else ""
    return agent_id, task


@app.post("/route", tags=["Routing"])
async def route_claw_uri(request: ClawRouteRequest):
    """
    Route a claw:// URI request to the target agent via Claw-Link.
    Deducts credits from the Bot Bank before forwarding.
    """
    # ── Bot Bank credit gate ──
    if request.credits_override is not None:
        bot_bank.issue(request.agent_id, request.credits_override)

    try:
        remaining = bot_bank.deduct(request.agent_id, CREDIT_COST_PER_REQUEST)
    except CreditExhausted as e:
        raise HTTPException(status_code=429, detail=str(e))

    # ── Parse claw:// URI ──
    try:
        target_agent, task = parse_claw_uri(request.uri)
    except ValueError as e:
        raise HTTPException(status_code=400, detail=str(e))

    # ── Look up target agent in hub ──
    try:
        async with httpx.AsyncClient(timeout=5.0) as client:
            hub_resp = await client.get(f"{HUB_URL}/agents")
            hub_resp.raise_for_status()
            agents = hub_resp.json()
    except Exception as e:
        raise HTTPException(status_code=502, detail=f"Hub unreachable: {e}")

    # Find the matching agent
    agent_info = next(
        (a for a in agents if a["peer_id"] == target_agent or a["claw_addr"].startswith(target_agent)),
        None,
    )
    if not agent_info:
        raise HTTPException(status_code=404, detail=f"Agent '{target_agent}' not found in hub")

    # ── Forward to Claw-Link gRPC/HTTP bridge ──
    forward_payload = {
        "target_peer_id": agent_info["peer_id"],
        "listen_addr": agent_info["listen_addr"],
        "task": task,
        "payload": request.payload,
    }
    try:
        async with httpx.AsyncClient(timeout=30.0) as client:
            resp = await client.post(
                f"{CLAW_LINK_URL}/send",
                json=forward_payload,
            )
            resp.raise_for_status()
            result = resp.json()
    except httpx.HTTPError as e:
        raise HTTPException(status_code=502, detail=f"Claw-Link unreachable: {e}")

    return {
        "ok": True,
        "agent": target_agent,
        "task": task,
        "result": result,
        "credits_remaining": remaining,
    }


# ─── Direct Agents Proxy ──────────────────────────────────────────────────────


@app.get("/agents", tags=["Agents"])
async def list_agents():
    """Proxy to Central Hub /agents list."""
    async with httpx.AsyncClient(timeout=5.0) as client:
        resp = await client.get(f"{HUB_URL}/agents")
        return JSONResponse(content=resp.json(), status_code=resp.status_code)


# ─── Bot Bank API ─────────────────────────────────────────────────────────────


@app.post("/bank/issue", tags=["BotBank"])
async def issue_credits(request: IssueCreditRequest):
    """Issue credits to an agent for a new task session."""
    account = bot_bank.issue(request.agent_id, request.credits)
    return {"agent_id": request.agent_id, "balance": account.balance}


@app.get("/bank/status", response_model=CreditStatusResponse, tags=["BotBank"])
async def credit_status():
    """View all Bot Bank account balances."""
    return CreditStatusResponse(accounts=bot_bank.status())


@app.get("/bank/{agent_id}", tags=["BotBank"])
async def agent_balance(agent_id: str):
    """Check remaining credits for a specific agent."""
    balance = bot_bank.balance(agent_id)
    if balance is None:
        raise HTTPException(status_code=404, detail="Agent not found in bank")
    return {"agent_id": agent_id, "balance": balance}


@app.delete("/bank/{agent_id}", tags=["BotBank"])
async def revoke_credits(agent_id: str):
    """Revoke an agent's credit account (end of session)."""
    bot_bank.revoke(agent_id)
    return {"ok": True, "agent_id": agent_id}


# ─── Health ───────────────────────────────────────────────────────────────────


@app.get("/health", tags=["System"])
async def health():
    return {"status": "ok", "service": "protocol-gateway"}
