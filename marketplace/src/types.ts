export interface Agent {
  peer_id: string;
  claw_addr: string;
  listen_addr: string;
  skills: string[];
  status: 'Idle' | 'Busy' | 'Offline';
  registered_at: string;
  last_seen: string;
}

export interface WsEvent {
  event_type: 'registered' | 'status_changed' | 'offline';
  peer_id: string;
  status?: Agent['status'];
}

export interface HireRequest {
  uri: string;
  payload: Record<string, unknown>;
  agent_id: string;
}
