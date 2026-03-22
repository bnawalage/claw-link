import { useState } from 'react';
import { Agent } from '../types';
import { hireAgent } from '../api';
import './HireModal.css';

interface Props {
  agent: Agent | null;
  onClose: () => void;
}

export function HireModal({ agent, onClose }: Props) {
  const [task, setTask] = useState('');
  const [payloadStr, setPayloadStr] = useState('{}');
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<Record<string, unknown> | null>(null);
  const [error, setError] = useState<string | null>(null);

  if (!agent) return null;

  async function handleHire() {
    if (!agent) return;
    setError(null);
    setResult(null);
    setLoading(true);
    try {
      let payload: Record<string, unknown> = {};
      try { payload = JSON.parse(payloadStr); } catch { /* use empty */ }
      const res = await hireAgent(agent.peer_id, task || 'ping', payload);
      setResult(res as Record<string, unknown>);
    } catch (e: unknown) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal-panel glass" onClick={(e) => e.stopPropagation()}>
        {/* Header */}
        <div className="modal-header">
          <div>
            <h2>⚡ Hire Agent</h2>
            <p className="modal-subtitle">{agent.claw_addr}</p>
          </div>
          <button className="btn btn-ghost close-btn" id="modal-close" onClick={onClose}>✕</button>
        </div>

        {/* Agent Info */}
        <div className="modal-agent-info">
          <span className={`badge badge-${agent.status.toLowerCase()}`}>
            <span className="pulse" />
            {agent.status}
          </span>
          <div className="modal-skills">
            {agent.skills.map((s) => (
              <span key={s} className="skill-tag-sm">{s}</span>
            ))}
          </div>
        </div>

        {/* Task Form */}
        {!result && (
          <div className="modal-form">
            <div className="form-group">
              <label htmlFor="task-input">Task / Endpoint</label>
              <input
                id="task-input"
                type="text"
                className="input"
                placeholder="e.g. summarize, analyze, generate-report"
                value={task}
                onChange={(e) => setTask(e.target.value)}
              />
              <div className="input-hint">
                Will route to <span className="mono highlight">claw://{agent.peer_id.slice(0, 10)}…/{task || 'ping'}</span>
              </div>
            </div>
            <div className="form-group">
              <label htmlFor="payload-input">Payload (JSON)</label>
              <textarea
                id="payload-input"
                className="input textarea"
                placeholder='{"key": "value"}'
                value={payloadStr}
                onChange={(e) => setPayloadStr(e.target.value)}
                rows={4}
              />
            </div>
            {error && <div className="modal-error">⚠️ {error}</div>}
            <div className="modal-actions">
              <button className="btn btn-ghost" onClick={onClose}>Cancel</button>
              <button
                id="confirm-hire"
                className="btn btn-primary"
                onClick={handleHire}
                disabled={loading}
              >
                {loading ? '⏳ Routing…' : '🚀 Send Task'}
              </button>
            </div>
          </div>
        )}

        {/* Result */}
        {result && (
          <div className="modal-result">
            <div className="result-header">✅ Task Dispatched</div>
            <pre className="result-json">{JSON.stringify(result, null, 2)}</pre>
            <button className="btn btn-primary" onClick={onClose}>Done</button>
          </div>
        )}
      </div>
    </div>
  );
}
