import { Agent, WsEvent } from './types';

const HUB_URL = import.meta.env.VITE_HUB_URL || 'http://localhost:3000';
const GATEWAY_URL = import.meta.env.VITE_GATEWAY_URL || 'http://localhost:8000';

export async function fetchAgents(): Promise<Agent[]> {
  const res = await fetch(`${HUB_URL}/agents`);
  if (!res.ok) throw new Error('Failed to fetch agents');
  return res.json();
}

export async function hireAgent(
  agentId: string,
  task: string,
  payload: Record<string, unknown> = {}
): Promise<unknown> {
  const res = await fetch(`${GATEWAY_URL}/route`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      uri: `claw://${agentId}/${task}`,
      payload,
      agent_id: agentId,
    }),
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({ detail: 'Unknown error' }));
    throw new Error(err.detail || 'Hire request failed');
  }
  return res.json();
}

export function connectWebSocket(onEvent: (evt: WsEvent) => void): WebSocket {
  const ws = new WebSocket(`${HUB_URL.replace('http', 'ws')}/ws`);
  ws.onmessage = (e) => {
    try {
      const evt: WsEvent = JSON.parse(e.data);
      onEvent(evt);
    } catch {/* ignore parse errors */}
  };
  return ws;
}
