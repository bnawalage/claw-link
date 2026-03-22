import { useState, useEffect, useCallback } from 'react';
import './index.css';
import { Agent, WsEvent } from './types';
import { fetchAgents, connectWebSocket } from './api';
import { Navbar } from './components/Navbar';
import { AgentGrid } from './components/AgentGrid';
import { HireModal } from './components/HireModal';
import { Dashboard } from './components/Dashboard';
import './App.css';

export default function App() {
  const [page, setPage] = useState<'marketplace' | 'dashboard'>('marketplace');
  const [agents, setAgents] = useState<Agent[]>([]);
  const [loading, setLoading] = useState(true);
  const [selectedAgent, setSelectedAgent] = useState<Agent | null>(null);
  const [hubConnected, setHubConnected] = useState(false);

  // Initial fetch
  const loadAgents = useCallback(async () => {
    try {
      const data = await fetchAgents();
      setAgents(data);
      setHubConnected(true);
    } catch {
      setHubConnected(false);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadAgents();
    const interval = setInterval(loadAgents, 30_000);
    return () => clearInterval(interval);
  }, [loadAgents]);

  // Real-time WebSocket updates
  useEffect(() => {
    let ws: WebSocket | null = null;
    let retryTimer: ReturnType<typeof setTimeout>;

    function connect() {
      try {
        ws = connectWebSocket((evt: WsEvent) => {
          setHubConnected(true);
          setAgents((prev) => {
            if (evt.event_type === 'registered') {
              // Trigger a fresh fetch for new registrations
              loadAgents();
              return prev;
            }
            if (evt.event_type === 'status_changed' && evt.status) {
              return prev.map((a) =>
                a.peer_id === evt.peer_id ? { ...a, status: evt.status! } : a
              );
            }
            if (evt.event_type === 'offline') {
              return prev.map((a) =>
                a.peer_id === evt.peer_id ? { ...a, status: 'Offline' } : a
              );
            }
            return prev;
          });
        });

        ws.onerror = () => setHubConnected(false);
        ws.onclose = () => {
          setHubConnected(false);
          retryTimer = setTimeout(connect, 5000);
        };
      } catch {
        retryTimer = setTimeout(connect, 5000);
      }
    }

    connect();
    return () => {
      ws?.close();
      clearTimeout(retryTimer);
    };
  }, [loadAgents]);

  return (
    <>
      <Navbar page={page} onNavigate={setPage} connectedToHub={hubConnected} />

      <main className="main-content">
        <div className="container">

          {page === 'marketplace' && (
            <>
              {/* Hero */}
              <div className="hero">
                <h1>
                  The <span className="gradient-text">Agentic Workforce</span>
                  <br />Marketplace
                </h1>
                <p className="hero-subtitle">
                  Hire specialized AI agents running on decentralized hardware
                  across the OpenClaw Mesh network.
                </p>
                <div className="hero-badges">
                  <span className="hero-badge">🔒 Zero-Trust P2P</span>
                  <span className="hero-badge">⚡ Instant Routing</span>
                  <span className="hero-badge">🧠 MCP-Powered</span>
                </div>
              </div>

              <AgentGrid agents={agents} loading={loading} onHire={setSelectedAgent} />
            </>
          )}

          {page === 'dashboard' && (
            <>
              <div className="page-header">
                <h1>📊 Network Dashboard</h1>
                <p className="page-subtitle">Real-time overview of the OpenClaw Mesh node network</p>
              </div>
              <Dashboard agents={agents} />
            </>
          )}
        </div>
      </main>

      <HireModal agent={selectedAgent} onClose={() => setSelectedAgent(null)} />
    </>
  );
}
