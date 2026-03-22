import { Agent } from '../types';
import './Dashboard.css';

interface Props {
  agents: Agent[];
}

export function Dashboard({ agents }: Props) {
  const total = agents.length;
  const idle = agents.filter((a) => a.status === 'Idle').length;
  const busy = agents.filter((a) => a.status === 'Busy').length;
  const offline = agents.filter((a) => a.status === 'Offline').length;
  const uptime = total > 0 ? Math.round(((idle + busy) / total) * 100) : 0;

  const allSkills = agents.flatMap((a) => a.skills);
  const skillCounts: Record<string, number> = {};
  for (const s of allSkills) skillCounts[s] = (skillCounts[s] || 0) + 1;
  const topSkills = Object.entries(skillCounts)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 6);

  return (
    <div className="dashboard">
      {/* Stats Grid */}
      <div className="stats-grid">
        <StatCard icon="🌐" label="Total Nodes" value={total} color="primary" id="stat-total" />
        <StatCard icon="🟢" label="Idle (Available)" value={idle} color="emerald" id="stat-idle" />
        <StatCard icon="🟡" label="Busy (Working)" value={busy} color="amber" id="stat-busy" />
        <StatCard icon="⚫" label="Offline" value={offline} color="muted" id="stat-offline" />
      </div>

      {/* Network Health */}
      <div className="dashboard-row">
        <div className="glass panel">
          <h3>🔗 Network Health</h3>
          <div className="health-bar-wrapper">
            <div className="health-bar-label">
              <span>Uptime</span>
              <span className="uptime-value">{uptime}%</span>
            </div>
            <div className="health-bar-track">
              <div
                className="health-bar-fill"
                style={{ width: `${uptime}%` }}
              />
            </div>
          </div>
          <div className="health-stats">
            <div className="health-stat">
              <span className="health-dot idle" />
              <span>{idle} available</span>
            </div>
            <div className="health-stat">
              <span className="health-dot busy" />
              <span>{busy} working</span>
            </div>
            <div className="health-stat">
              <span className="health-dot offline" />
              <span>{offline} offline</span>
            </div>
          </div>
        </div>

        {/* Top Skills */}
        <div className="glass panel">
          <h3>🧠 Top Skills in Network</h3>
          {topSkills.length === 0 ? (
            <p className="no-skills">No skills registered yet</p>
          ) : (
            <div className="skill-bars">
              {topSkills.map(([skill, count]) => (
                <div key={skill} className="skill-bar-row">
                  <span className="skill-bar-label">{skill}</span>
                  <div className="skill-bar-track">
                    <div
                      className="skill-bar-fill"
                      style={{ width: `${Math.round((count / total) * 100)}%` }}
                    />
                  </div>
                  <span className="skill-bar-count">{count}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

interface StatCardProps {
  icon: string;
  label: string;
  value: number;
  color: 'primary' | 'emerald' | 'amber' | 'muted';
  id: string;
}

function StatCard({ icon, label, value, color, id }: StatCardProps) {
  return (
    <div className={`stat-card glass stat-${color}`} id={id}>
      <div className="stat-icon">{icon}</div>
      <div className="stat-body">
        <div className="stat-value">{value}</div>
        <div className="stat-label">{label}</div>
      </div>
    </div>
  );
}
