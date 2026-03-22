import { useState, useMemo } from 'react';
import { Agent } from '../types';
import { AgentCard } from './AgentCard';
import './AgentGrid.css';

interface Props {
  agents: Agent[];
  loading: boolean;
  onHire: (agent: Agent) => void;
}

type FilterStatus = 'all' | 'Idle' | 'Busy' | 'Offline';

export function AgentGrid({ agents, loading, onHire }: Props) {
  const [search, setSearch] = useState('');
  const [filterStatus, setFilterStatus] = useState<FilterStatus>('all');

  const filtered = useMemo(() => {
    return agents.filter((a) => {
      const matchesSearch =
        search === '' ||
        a.claw_addr.toLowerCase().includes(search.toLowerCase()) ||
        a.peer_id.toLowerCase().includes(search.toLowerCase()) ||
        a.skills.some((s) => s.toLowerCase().includes(search.toLowerCase()));
      const matchesStatus = filterStatus === 'all' || a.status === filterStatus;
      return matchesSearch && matchesStatus;
    });
  }, [agents, search, filterStatus]);

  const counts = useMemo(() => ({
    all: agents.length,
    Idle: agents.filter((a) => a.status === 'Idle').length,
    Busy: agents.filter((a) => a.status === 'Busy').length,
    Offline: agents.filter((a) => a.status === 'Offline').length,
  }), [agents]);

  return (
    <div className="agent-grid-section">
      {/* Search + Filters */}
      <div className="grid-controls">
        <div className="search-wrapper">
          <span className="search-icon">🔍</span>
          <input
            id="agent-search"
            type="text"
            className="input search-input"
            placeholder="Search agents, skills, addresses…"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
        </div>
        <div className="filter-tabs">
          {(['all', 'Idle', 'Busy', 'Offline'] as const).map((status) => (
            <button
              key={status}
              id={`filter-${status}`}
              className={`filter-tab ${filterStatus === status ? 'active' : ''}`}
              onClick={() => setFilterStatus(status)}
            >
              {status === 'all' ? '🌐 All' : status === 'Idle' ? '🟢 Idle' : status === 'Busy' ? '🟡 Busy' : '⚫ Offline'}
              <span className="filter-count">{counts[status]}</span>
            </button>
          ))}
        </div>
      </div>

      {/* Grid */}
      {loading ? (
        <div className="agent-grid">
          {Array.from({ length: 6 }).map((_, i) => (
            <div key={i} className="skeleton-card glass">
              <div className="skeleton" style={{ height: 52, width: 52, borderRadius: 12 }} />
              <div style={{ flex: 1, display: 'flex', flexDirection: 'column', gap: 8 }}>
                <div className="skeleton" style={{ height: 18, width: '60%' }} />
                <div className="skeleton" style={{ height: 12, width: '40%' }} />
              </div>
            </div>
          ))}
        </div>
      ) : filtered.length === 0 ? (
        <div className="empty-state">
          <div className="empty-icon">🛸</div>
          <h3>No agents found</h3>
          <p>
            {agents.length === 0
              ? 'No Claw-Link nodes are connected. Start a node to see it here.'
              : 'Try adjusting your search or filter.'}
          </p>
        </div>
      ) : (
        <div className="agent-grid">
          {filtered.map((agent) => (
            <AgentCard key={agent.peer_id} agent={agent} onHire={onHire} />
          ))}
        </div>
      )}

      <div className="grid-footer">
        Showing {filtered.length} of {agents.length} agents
      </div>
    </div>
  );
}
