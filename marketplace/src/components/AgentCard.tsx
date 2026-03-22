import { Agent } from '../types';
import './AgentCard.css';

interface Props {
  agent: Agent;
  onHire: (agent: Agent) => void;
}

const STATUS_LABEL: Record<Agent['status'], string> = {
  Idle: 'Idle',
  Busy: 'Busy',
  Offline: 'Offline',
};

const SKILL_COLORS = [
  '#6366f1', '#06b6d4', '#10b981', '#f59e0b', '#f43f5e',
  '#a855f7', '#3b82f6', '#ec4899',
];

function skillColor(skill: string): string {
  let hash = 0;
  for (const c of skill) hash = (hash * 31 + c.charCodeAt(0)) & 0xffffff;
  return SKILL_COLORS[hash % SKILL_COLORS.length];
}

export function AgentCard({ agent, onHire }: Props) {
  const statusClass = agent.status.toLowerCase();
  const shortId = agent.peer_id.slice(0, 12) + '…';
  const lastSeen = new Date(agent.last_seen).toLocaleTimeString();

  return (
    <div className={`agent-card glass fade-in ${statusClass}`}>
      {/* Header */}
      <div className="card-header">
        <div className="card-avatar">
          <span className="avatar-icon">🤖</span>
          <span className={`badge badge-${statusClass}`}>
            <span className="pulse" />
            {STATUS_LABEL[agent.status]}
          </span>
        </div>
        <div className="card-meta">
          <h3 className="claw-addr">{agent.claw_addr}</h3>
          <p className="peer-id mono">{shortId}</p>
        </div>
      </div>

      {/* Skills */}
      <div className="skill-list">
        {agent.skills.length > 0 ? (
          agent.skills.map((skill) => (
            <span
              key={skill}
              className="skill-tag"
              style={{ '--skill-color': skillColor(skill) } as React.CSSProperties}
            >
              {skill}
            </span>
          ))
        ) : (
          <span className="skill-empty">No skills listed</span>
        )}
      </div>

      {/* Footer */}
      <div className="card-footer">
        <span className="last-seen">Last seen {lastSeen}</span>
        <button
          className="btn btn-primary hire-btn"
          disabled={agent.status !== 'Idle'}
          onClick={() => onHire(agent)}
          id={`hire-${agent.peer_id.slice(0, 8)}`}
        >
          {agent.status === 'Idle' ? '⚡ Hire' : '🔒 Unavailable'}
        </button>
      </div>
    </div>
  );
}
