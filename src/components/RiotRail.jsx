import { Activity, Bot, GitBranch, Home, ListChecks, RadioTower, Swords } from "lucide-react";

const items = [
  ["deck", "DECK", Home],
  ["pit", "PIT", ListChecks],
  ["arena", "ARENA", Bot],
  ["git", "GIT", GitBranch],
  ["war-room", "WAR ROOM", Swords],
  ["noise", "NOISE", Activity],
];

export default function RiotRail({ page, onNavigate }) {
  return <aside className="riot-rail">
    <div className="rail-mark"><span className="mark-skull">R</span><span className="rail-brand">DX</span></div>
    <nav className="rail-nav" aria-label="Main navigation">
      {items.map(([id, label, Icon]) => <button key={id} className={`rail-item ${page === id ? "active" : ""}`} onClick={() => onNavigate(id)} title={label}>
        <Icon size={20} strokeWidth={2.4} /><span>{label}</span>
      </button>)}
    </nav>
    <div className="rail-bottom">
      <div className="switchboard"><RadioTower size={17}/><span>RIOT<br/>SWITCH</span><b>↘</b></div>
      <div className="rail-sticker">ROCK<br/>SOUL</div>
      <span className="rail-version">LOCAL BUILD / 0.1</span>
    </div>
  </aside>;
}
