import { useEffect, useState } from "react";
import { Activity, ArrowUpRight, GitBranch, Play, Plus, RefreshCw, Workflow } from "lucide-react";
import AgentPortrait from "../components/AgentPortrait";
import IssueRow from "../components/IssueRow";
import { call } from "../lib/api";

export function Pit({ issues, onCreate, onStatusChange }) {
  const [filter, setFilter] = useState("all");
  const visible = issues.filter(item => filter === "all" || item.status === filter);
  return <section className="page-content workspace-page">
    <PageTitle kicker="01 / WORK QUEUE" title="THE PIT" subtitle="Every loose end. Every sharp edge. One place to throw down." action={<button className="riot-button" onClick={onCreate}><Plus size={16}/> NEW ISSUE</button>}/>
    <div className="filter-strip">{["all","open","blocked","running","review","interrupted","done"].map(key => <button key={key} className={filter===key?"selected":""} onClick={() => setFilter(key)}>{key.toUpperCase()} <b>{key==="all" ? issues.length : issues.filter(x=>x.status===key).length}</b></button>)}</div>
    <div className="large-issue-list">{visible.map(issue => <IssueRow key={issue.id} issue={issue} onStatusChange={onStatusChange}/>)}
      {!visible.length && <div className="empty-state large-empty"><b>NOTHING IN THIS CORNER.</b><span>Create an issue or change the current filter.</span></div>}
    </div>
  </section>;
}

export function Arena({ agents, agentRuns, repositories, issues, onRefresh }) {
  const [repoId, setRepoId] = useState(repositories[0]?.id || "");
  const [agentId, setAgentId] = useState(agents.find(agent => agent.available && agent.provider !== "manual")?.id || "codex");
  const [issueId, setIssueId] = useState("");
  const [prompt, setPrompt] = useState("");
  const [busy, setBusy] = useState(false);
  const [approved, setApproved] = useState(false);
  const [notice, setNotice] = useState("");
  const [output, setOutput] = useState([]);
  useEffect(() => {
    const receive = event => setOutput(current => [...current, event.detail || {}].slice(-100));
    window.addEventListener("rocksoul:agent-output", receive);
    return () => window.removeEventListener("rocksoul:agent-output", receive);
  }, []);
  useEffect(() => { if (!repoId && repositories[0]) setRepoId(repositories[0].id); }, [repositories, repoId]);
  useEffect(() => {
    const available = agents.find(agent => agent.available && agent.provider !== "manual");
    if (available && !agents.some(agent => agent.id === agentId && agent.available)) setAgentId(available.id);
  }, [agents, agentId]);
  async function stop(runId) {
    try {
      await call("stop_agent_run", { runId });
      setNotice("STOP REQUESTED · " + runId);
      await onRefresh();
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    }
  }
  async function launch() {
    if (!repoId || !prompt.trim()) return;
    setBusy(true); setNotice("");
    try {
      const result = await call("start_agent_run", { repositoryId: repoId, agentId, issueId: issueId || null, prompt: prompt.trim(), approved });
      setNotice("RUN STARTED · " + (result?.id || result?.run_id || "PROCESS CREATED"));
      setPrompt(""); setApproved(false); await onRefresh();
    } catch (error) { setNotice(error instanceof Error ? error.message : String(error)); }
    finally { setBusy(false); }
  }
  return <section className="page-content workspace-page">
    <PageTitle kicker="02 / AUTONOMOUS CREW" title="AGENT ARENA" subtitle="Pick a worker. Give it a mission. Keep the work isolated."/>
    <div className="arena-roster">{agents.map((agent,index) => <article className="roster-card" key={agent.id}><AgentPortrait variant={["commander","builder","hunter","tester"][index%4]}/><div><span className="eyebrow">{agent.role}</span><h3>{agent.name}</h3><p>{agent.capability}</p><span className={`agent-state ${agent.available?"online":"offline"}`}><i/>{agent.available?"CLI DETECTED":"CLI NOT FOUND"}</span></div><b className="roster-index">0{index+1}</b></article>)}</div>
    <div className="riot-panel launch-panel"><div className="panel-heading pink"><span>DEPLOY YOUR CREW</span><span className="micro-label">WORKTREE ISOLATION ENABLED</span></div>
      <div className="launch-fields"><label className="field-label">AGENT<select value={agentId} onChange={e=>setAgentId(e.target.value)}>{agents.map(agent=><option key={agent.id} value={agent.id} disabled={!agent.available || agent.provider === "manual"}>{agent.name} — {agent.provider}{agent.available ? "" : " (offline)"}</option>)}</select></label>
      <label className="field-label">REPOSITORY<select value={repoId} onChange={e=>setRepoId(e.target.value)}><option value="">SELECT REPOSITORY</option>{repositories.map(repo=><option key={repo.id} value={repo.id}>{repo.name}</option>)}</select></label>
      <label className="field-label">LINK ISSUE (OPTIONAL)<select value={issueId} onChange={e=>setIssueId(e.target.value)}><option value="">NO ISSUE LINKED</option>{issues.map(issue=><option key={issue.id} value={issue.id}>{issue.issue_key} — {issue.title}</option>)}</select></label></div>
      <label className="field-label">THE MISSION<textarea rows={5} value={prompt} onChange={e=>setPrompt(e.target.value)} placeholder="Describe the change, constraints, acceptance criteria, and files to inspect..."/></label>
      <label className="agent-approval"><input type="checkbox" checked={approved} onChange={e=>setApproved(e.target.checked)}/><span><b>I APPROVE THIS RUN</b><small>Allow the selected CLI to work from this isolated Git worktree. This is not an OS sandbox; the CLI may retain your user account permissions.</small></span></label>
      <div className="launch-footer"><span>Approval is local. Review changes; provider-level permissions still apply.</span><button className="riot-button" disabled={busy || !approved || !repoId || !prompt.trim() || !agents.some(agent => agent.id === agentId && agent.available && agent.provider !== "manual")} onClick={launch}><Play size={16}/>{busy?"LAUNCHING...":"LAUNCH AGENT"}</button></div>
      {notice && <p className="inline-notice">{notice}</p>}
    </div>
    <div className="riot-panel run-history">
      <div className="panel-heading cream"><span>RUN HISTORY / WORKTREE QUEUE</span><span>{agentRuns.length} RECORDED</span></div>
      {agentRuns.map(run => <div className="run-row" key={run.id}>
        <span className={"run-status " + run.status}>{run.status.toUpperCase()}</span>
        <div><b>{run.agent_name} → {run.repository_name}</b><small>{run.branch_name} · {run.issue_key || "NO ISSUE LINKED"}</small></div>
        <code>{run.id.slice(0, 8)}</code>
        {["running", "stopping"].includes(run.status) && <button className="stop-run" onClick={() => stop(run.id)}>STOP</button>}
      </div>)}
      {!agentRuns.length && <div className="empty-state"><b>NO RUNS YET.</b><span>Agent execution history will be retained here.</span></div>}
    </div>
    <div className="riot-panel output-panel">
      <div className="panel-heading purple-head"><span>LIVE AGENT TRANSMISSION</span><span>{output.length} CAPTURED LINES</span></div>
      <pre className="terminal-output agent-output">{output.length ? output.map(line => "[" + (line.stream || "output") + "] " + (line.line || "")).join("\n") : "Waiting for an agent run. Output streams appear here while a process is active."}</pre>
    </div>
  </section>;
}

export function Git({ repositories, onAddRepository, onRefresh }) {
  const [path,setPath] = useState("");
  const [selected,setSelected] = useState(repositories[0]?.id || "");
  const [snapshot,setSnapshot] = useState(null);
  const [loading,setLoading] = useState(false);
  const [error,setError] = useState("");
  useEffect(()=>{if(!selected && repositories[0])setSelected(repositories[0].id);},[repositories,selected]);
  async function inspect(kind="status") {
    if(!selected) return;
    setLoading(true);setError("");
    try{setSnapshot(await call("git_snapshot",{repositoryId:selected,view:kind}));}
    catch(e){setError(e instanceof Error?e.message:String(e));}
    finally{setLoading(false);}
  }
  async function add(event){event.preventDefault();if(!path.trim())return;setError("");try{await onAddRepository(path.trim());setPath("");}catch(e){setError(e instanceof Error?e.message:String(e));}}
  return <section className="page-content workspace-page">
    <PageTitle kicker="03 / SOURCE CONTROL" title="GIT JUNGLE" subtitle="Your checkouts. Your branches. No remote dependency required." action={<button className="outline-button" onClick={onRefresh}><RefreshCw size={15}/> REFRESH</button>}/>
    <div className="git-layout"><div className="riot-panel repo-panel"><div className="panel-heading cream"><span>REGISTERED REPOSITORIES</span><span>{repositories.length} LOCAL</span></div>
      {repositories.map(repo=><button key={repo.id} className={`repo-select ${selected===repo.id?"selected":""}`} onClick={()=>{setSelected(repo.id);setSnapshot(null);}}><GitBranch size={18}/><span><b>{repo.name}</b><small>{repo.path}</small></span><ArrowUpRight size={15}/></button>)}
      <form className="add-repo" onSubmit={add}><label className="field-label">ADD LOCAL CHECKOUT<input value={path} onChange={e=>setPath(e.target.value)} placeholder="C:\\Projects\\my-repo or /home/me/repo"/></label><button className="riot-button" disabled={!path.trim()}><Plus size={15}/> CONNECT</button></form>
    </div><div className="riot-panel git-inspector"><div className="panel-heading purple-head"><span>WORKTREE INSPECTOR</span><span className="micro-label">READ-ONLY SNAPSHOT</span></div>
      <div className="git-actions">{["status","log","diff","branches"].map(key=><button key={key} className="outline-button" onClick={()=>inspect(key)} disabled={!selected||loading}>{key.toUpperCase()}</button>)}</div>
      {loading?<div className="empty-state"><RefreshCw className="spin"/><span>READING THE REPOSITORY...</span></div>:error?<pre className="terminal-output error-output">{error}</pre>:snapshot?<><div className="git-meta"><b>{snapshot.name}</b><span>⑂ {snapshot.branch}</span></div><pre className="terminal-output">{snapshot.output || snapshot.status || "Clean working tree."}</pre></>:<div className="empty-state"><GitBranch size={30}/><b>SELECT A REPOSITORY.</b><span>Inspect local status, recent commits, diffs, and branches.</span></div>}
    </div></div>
  </section>;
}

export function WarRoom({ projects, milestones, onCreateProject, onCreateMilestone, onMilestoneStatus }) {
  const [name,setName] = useState("");
  const [description,setDescription] = useState("");
  const [projectId,setProjectId] = useState("");
  const [milestoneTitle,setMilestoneTitle] = useState("");
  const [milestoneDescription,setMilestoneDescription] = useState("");
  const [dueAt,setDueAt] = useState("");
  const [notice,setNotice] = useState("");
  useEffect(() => {
    if (!projectId && projects[0]) setProjectId(projects[0].id);
    if (projectId && !projects.some(project => project.id === projectId)) setProjectId(projects[0]?.id || "");
  }, [projects, projectId]);

  async function submitProject(event) {
    event.preventDefault();
    if (!name.trim()) return;
    try {
      await onCreateProject({name:name.trim(),description:description.trim()});
      setName("");
      setDescription("");
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    }
  }

  async function submitMilestone(event) {
    event.preventDefault();
    if (!projectId || !milestoneTitle.trim()) return;
    try {
      await onCreateMilestone({
        projectId,
        title: milestoneTitle.trim(),
        description: milestoneDescription.trim(),
        dueAt: dueAt || null,
      });
      setMilestoneTitle("");
      setMilestoneDescription("");
      setDueAt("");
      setNotice("MILESTONE ADDED TO THE PLAN.");
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    }
  }

  return <section className="page-content workspace-page">
    <PageTitle kicker="04 / STRATEGY & MILESTONES" title="WAR ROOM" subtitle="Turn the big idea into small moves that can actually ship."/>
    <form className="riot-panel project-create" onSubmit={submitProject}>
      <div className="panel-heading cream"><span><Workflow size={15}/> NEW PROJECT</span><span className="micro-label">LOCAL PLAN</span></div>
      <div className="project-fields">
        <input value={name} onChange={e=>setName(e.target.value)} placeholder="PROJECT CODENAME"/>
        <input value={description} onChange={e=>setDescription(e.target.value)} placeholder="What does success look like?"/>
        <button className="riot-button" disabled={!name.trim()}><Plus size={15}/> CREATE PROJECT</button>
      </div>
    </form>

    <form className="riot-panel milestone-create" onSubmit={submitMilestone}>
      <div className="panel-heading pink"><span>BUILD THE ROADMAP</span><span className="micro-label">MILESTONE PLANNER</span></div>
      <div className="milestone-fields">
        <label className="field-label">PROJECT
          <select value={projectId} onChange={e=>setProjectId(e.target.value)} disabled={!projects.length}>
            <option value="">SELECT PROJECT</option>
            {projects.map(project=><option key={project.id} value={project.id}>{project.name}</option>)}
          </select>
        </label>
        <label className="field-label">MILESTONE TITLE
          <input value={milestoneTitle} onChange={e=>setMilestoneTitle(e.target.value)} placeholder="e.g. First playable build"/>
        </label>
        <label className="field-label">TARGET DATE
          <input type="date" value={dueAt} onChange={e=>setDueAt(e.target.value)}/>
        </label>
        <label className="field-label milestone-description">SUCCESS CRITERIA
          <input value={milestoneDescription} onChange={e=>setMilestoneDescription(e.target.value)} placeholder="What must be true to complete it?"/>
        </label>
        <button className="riot-button" disabled={!projectId || !milestoneTitle.trim()}><Plus size={15}/> ADD MILESTONE</button>
      </div>
    </form>

    <div className="milestone-board">
      <div className="milestone-board-head"><span>MISSION BOARD</span><span>{milestones.length} MILESTONES / {milestones.filter(item=>item.status==="done").length} COMPLETE</span></div>
      {milestones.map((milestone,index)=><article className="milestone-row" key={milestone.id}>
        <span className="milestone-index">{String(index+1).padStart(2,"0")}</span>
        <div className="milestone-main"><b>{milestone.title}</b><small>{milestone.project_name} · {milestone.description || "No success criteria recorded"}</small></div>
        <span className="milestone-date">{milestone.due_at || "NO TARGET"}</span>
        <select className={"milestone-status "+milestone.status} aria-label={"Status for "+milestone.title} value={milestone.status} onChange={e=>onMilestoneStatus(milestone.id,e.target.value)}>
          <option value="planned">PLANNED</option>
          <option value="in_progress">IN PROGRESS</option>
          <option value="blocked">BLOCKED</option>
          <option value="done">DONE</option>
        </select>
      </article>)}
      {!milestones.length&&<div className="empty-state large-empty"><b>NO MILESTONES ON THE BOARD.</b><span>Create a project, then add its first checkpoint above.</span></div>}
    </div>

    <div className="project-grid">
      {projects.map((project,index)=><article className="project-card" key={project.id}>
        <span className="project-number">0{index+1}</span>
        <span className="eyebrow">ACTIVE OPERATION</span>
        <h3>{project.name}</h3>
        <p>{project.description||"No mission statement recorded yet."}</p>
        <div className="project-progress"><span style={{width:(milestones.filter(item=>item.project_id===project.id&&item.status==="done").length / Math.max(1,milestones.filter(item=>item.project_id===project.id).length) * 100)+"%"}}/></div>
        <footer><span>{project.status.toUpperCase()}</span><span>{milestones.filter(item=>item.project_id===project.id&&item.status==="done").length}/{milestones.filter(item=>item.project_id===project.id).length} MILESTONES DONE</span></footer>
      </article>)}
      {!projects.length&&<div className="empty-state large-empty"><b>NO ACTIVE OPERATIONS.</b><span>Create a project to start organizing milestones and work.</span></div>}
    </div>
    {notice&&<p className="inline-notice">{notice}</p>}
  </section>;
}

export function Noise({ events }) {
  return <section className="page-content workspace-page"><PageTitle kicker="05 / EVENT INTELLIGENCE" title="NOISE TAPE" subtitle="The machine remembers. A readable trail of what happened and when."/>
    <div className="riot-panel noise-log"><div className="panel-heading purple-head"><span><Activity size={15}/> LOCAL EVENT STREAM</span><span className="micro-label">APPEND-ONLY JOURNAL</span></div>
      {events.map(event=><article className="noise-log-row" key={event.id}><span className="noise-led"/><span className="noise-kind">{event.kind.toUpperCase()}</span><b>{event.message}</b><time>{new Date(event.created_at).toLocaleString()}</time></article>)}
      {!events.length&&<div className="empty-state large-empty"><b>NO SIGNAL. NO DRAMA.</b><span>Issue changes, repository activity, and agent output will be recorded here.</span></div>}
    </div>
  </section>;
}

function PageTitle({kicker,title,subtitle,action}) {
  return <header className="workspace-title"><div><span className="eyebrow">{kicker}</span><h1>{title}</h1><p>{subtitle}</p></div>{action}</header>;
}
