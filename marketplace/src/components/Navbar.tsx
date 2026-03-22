import './Navbar.css';

interface Props {
  page: 'marketplace' | 'dashboard';
  onNavigate: (page: 'marketplace' | 'dashboard') => void;
  connectedToHub: boolean;
}

export function Navbar({ page, onNavigate, connectedToHub }: Props) {
  return (
    <nav className="navbar">
      <div className="navbar-inner">
        {/* Brand */}
        <div className="navbar-brand">
          <span className="brand-icon">🛸</span>
          <div>
            <span className="brand-name">OpenClaw</span>
            <span className="brand-tag">Mesh</span>
          </div>
        </div>

        {/* Nav Links */}
        <div className="nav-links">
          <button
            id="nav-marketplace"
            className={`nav-link ${page === 'marketplace' ? 'active' : ''}`}
            onClick={() => onNavigate('marketplace')}
          >
            🌐 Marketplace
          </button>
          <button
            id="nav-dashboard"
            className={`nav-link ${page === 'dashboard' ? 'active' : ''}`}
            onClick={() => onNavigate('dashboard')}
          >
            📊 Dashboard
          </button>
        </div>

        {/* Hub status */}
        <div className="hub-status">
          <span className={`hub-dot ${connectedToHub ? 'connected' : 'disconnected'}`} />
          <span className="hub-label">{connectedToHub ? 'Hub Online' : 'Hub Offline'}</span>
        </div>
      </div>
    </nav>
  );
}
