import { Bot, Database, RefreshCw, ShieldCheck, X } from "lucide-react";

export default function SettingsDialog({ agents, onClose, onRefresh }) {
  return <div className="modal-backdrop" onMouseDown={event => event.target === event.currentTarget && onClose()}>
    <section className="settings-dialog">
      <header className="dialog-head">
        <div><span className="eyebrow">SYSTEM / LOCAL CONFIGURATION</span><h2>RIOT SWITCHBOARD</h2></div>
        <button className="icon-button" onClick={onClose} aria-label="Close settings"><X/></button>
      </header>
      <div className="settings-status"><span className="local-pill"><i/> LOCAL MODE ACTIVE</span><span className="micro-label">NO ROCKSOUL CLOUD ACCOUNT</span></div>
      <div className="settings-section">
        <h3><Database size={16}/> DATA & STORAGE</h3>
        <div className="settings-row"><span>Operational database</span><b>SQLite / WAL</b></div>
        <div className="settings-row"><span>Storage location</span><b>OS APPLICATION DATA</b></div>
        <div className="settings-row"><span>Repository state</span><b>LOCAL CHECKOUTS</b></div>
      </div>
      <div className="settings-section">
        <h3><Bot size={16}/> AGENT CLI AVAILABILITY</h3>
        {agents.map(agent => <div className="settings-row" key={agent.id}>
          <span>{agent.name} / {agent.provider}</span>
          <b className={agent.available ? "setting-good" : "setting-muted"}>{agent.provider === "manual" ? "MANUAL ROLE" : agent.available ? "DETECTED" : "NOT FOUND"}</b>
        </div>)}
        <button className="outline-button settings-refresh" onClick={onRefresh}><RefreshCw size={14}/> RESCAN AGENTS</button>
      </div>
      <div className="settings-note"><ShieldCheck size={17}/><span>Agent launches require explicit approval and use isolated Git worktrees, not OS-level sandboxes. Some provider CLIs retain your user account file and process permissions. Review provider controls and inspect changes before merging.</span></div>
      <footer><span>ROCKSOUL - DX / 0.1.0</span><span>YOUR MACHINE / YOUR RULES</span></footer>
    </section>
  </div>;
}
