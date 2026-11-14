import { ArrowUpRight, GitCommitHorizontal, Plus, Radio, ShieldAlert, Zap } from "lucide-react";
import AgentPortrait from "../components/AgentPortrait";
import IssueRow from "../components/IssueRow";

const agentArt = ["commander", "builder", "hunter", "tester"];

export default function Deck({ stats, issues, agents, repositories, events, onCreate, onStatusChange, onNavigate }) {
  const activeIssues = issues.filter(item => !["done", "closed"].includes(item.status)).slice(0, 4);
  const displayAgents = agents.slice(0, 4);
  return <main className="page-content deck-page">
    <section className="deck-hero">
      <div className="hero-copy"><span className="eyebrow"><i/> LOCAL DEVELOPMENT / LIVE OPERATIONS</span><h1>WHAT'S ON<br/><em>FIRE?</em></h1><p>YOUR DEVELOPMENT CHAOS, UNDER CONTROL.</p>
        <div className="hero-stats">
          <div><b>{String(stats.active).padStart(2,"0")}</b><span>ACTIVE<br/>TASKS</span></div>
          <div><b className="orange">{String(stats.blocked).padStart(2,"0")}</b><span>BLOCKED</span></div>
          <div><b className="purple">{String(stats.running).padStart(2,"0")}</b><span>RUNNING</span></div>
          <div><b>{String(stats.review).padStart(2,"0")}</b><span>REVIEW</span></div>
        </div>
      </div>
      <div className="hero-art"><div className="halftone-orb"/><div className="hero-sigil">DX</div><div className="hero-quote">LOOK LIKE A RIOT.<br/>WORK LIKE A MACHINE.</div><span className="impact-mark">✳</span></div>
    </section>
    <div className="deck-grid">
      <section className="riot-panel incoming-panel">
        <div className="panel-heading cream"><span>01 / INCOMING CHAOS</span><button onClick={() => onNavigate("pit")}>ALL TASKS <ArrowUpRight size={15}/></button></div>
        <div className="issue-list">
          {activeIssues.length ? activeIssues.map(issue => <IssueRow key={issue.id} issue={issue} compact onStatusChange={onStatusChange}/>) :
            <div className="empty-state"><b>THE PIT IS QUIET.</b><span>Drop the first task into the machine.</span><button onClick={onCreate}>CREATE FIRST ISSUE <Plus size={14}/></button></div>}
        </div>
        <button className="panel-footer-action" onClick={onCreate}><Plus size={15}/> ADD TO THE PILE</button>
      </section>
      <section className="riot-panel arena-panel">
        <div className="panel-heading pink"><span>02 / AGENT ARENA</span><button onClick={() => onNavigate("arena")}>ENTER ARENA <ArrowUpRight size={15}/></button></div>
        <div className="agent-grid">
          {displayAgents.map((agent, index) => <div className="agent-card" key={agent.id}>
            <AgentPortrait variant={agentArt[index] || "commander"}/>
            <div className="agent-name">{agent.name}</div><small>{agent.role}</small>
            <span className={`agent-state ${agent.available ? "online" : "offline"}`}><i/>{agent.available ? "AVAILABLE" : "NOT INSTALLED"}</span>
            <span className="agent-capability">{agent.capability}</span>
          </div>)}
          {!displayAgents.length && <div className="empty-state"><b>CREW NOT ASSEMBLED.</b><span>Install a supported local agent CLI to begin.</span></div>}
        </div>
      </section>
      <section className="riot-panel git-panel">
        <div className="panel-heading cream"><span>03 / GIT JUNGLE</span><button onClick={() => onNavigate("git")}>REPOSITORIES <ArrowUpRight size={15}/></button></div>
        {repositories.length ? <div className="repo-list">{repositories.slice(0,3).map(repo => <div className="repo-row" key={repo.id}><span className="repo-glyph">⑂</span><div><b>{repo.name}</b><small>{repo.branch || repo.default_branch || "branch unknown"}</small></div><span className="repo-dot"/><small>LOCAL</small></div>)}</div> :
          <div className="empty-state compact-empty"><b>NO REPOSITORIES YET.</b><span>Connect a local Git checkout in GIT.</span><button onClick={() => onNavigate("git")}>CONNECT REPOSITORY <Plus size={14}/></button></div>}
      </section>
      <section className="riot-panel noise-panel">
        <div className="panel-heading purple-head"><span><Radio size={15}/> 04 / NOISE TAPE</span><button onClick={() => onNavigate("noise")}>FULL LOG <ArrowUpRight size={15}/></button></div>
        <div className="event-list">{events.slice(0,5).map(event => <div className="event-row" key={event.id}><span className="event-icon">{event.kind === "agent" ? <Zap/> : event.kind === "git" ? <GitCommitHorizontal/> : <ShieldAlert/>}</span><div><b>{event.message}</b><small>{new Date(event.created_at).toLocaleTimeString([], {hour:"2-digit",minute:"2-digit"})}</small></div></div>)}
          {!events.length && <div className="empty-state mini-empty"><b>NO TRANSMISSIONS.</b><span>System events will appear here.</span></div>}
        </div>
      </section>
    </div>
    <button className="create-chaos" onClick={onCreate}><span>+</span><b>CREATE<br/>NEW CHAOS</b><ArrowUpRight size={25}/><small>NEW IDEA? NEW ISSUE? NEW REVOLUTION.</small></button>
  </main>;
}
