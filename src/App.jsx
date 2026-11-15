import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Command, Search, X } from "lucide-react";
import RiotRail from "./components/RiotRail";
import Topbar from "./components/Topbar";
import CreateIssueDialog from "./components/CreateIssueDialog";
import SettingsDialog from "./components/SettingsDialog";
import Deck from "./features/Deck";
import { Arena, Git, Noise, Pit, WarRoom } from "./features/WorkspaceScreens";
import { isDesktop } from "./lib/api";
import { useAppStore } from "./store/useAppStore";

const pageTitles = { deck: "RIOT DECK", pit: "THE PIT", arena: "AGENT ARENA", git: "GIT JUNGLE", "war-room": "WAR ROOM", noise: "NOISE TAPE" };

export default function App() {
  const [createOpen,setCreateOpen] = useState(false);
  const [settingsOpen,setSettingsOpen] = useState(false);
  const [commandOpen,setCommandOpen] = useState(false);
  const [commandQuery,setCommandQuery] = useState("");
  const { page,setPage,refresh,stats,issues,agents,agentRuns,repositories,projects,milestones,events,selectedRepository,setSelectedRepository,createIssue,updateIssue,createProject,createMilestone,updateMilestone,addRepository,error } = useAppStore();

  useEffect(()=>{ refresh(); },[refresh]);
  useEffect(()=>{
    const onKey = event => {
      if((event.ctrlKey || event.metaKey) && event.key.toLowerCase()==="k"){event.preventDefault();setCommandOpen(true);}
      if(event.key==="Escape"){setCreateOpen(false);setSettingsOpen(false);setCommandOpen(false);}
    };
    window.addEventListener("keydown",onKey);
    return ()=>window.removeEventListener("keydown",onKey);
  },[]);
  useEffect(()=>{
    if(!isDesktop()) return undefined;
    let disposed = false;
    const unlisteners = [];
    listen("agent-output",event=>{ window.dispatchEvent(new CustomEvent("rocksoul:agent-output",{detail:event.payload})); }).then(fn=>{ if (disposed) fn(); else unlisteners.push(fn); });
    listen("agent-finished",()=>refresh()).then(fn=>{ if (disposed) fn(); else unlisteners.push(fn); });
    return ()=>{ disposed = true; unlisteners.forEach(fn=>fn()); };
  },[refresh]);

  const runCommand = item => {
    setCommandOpen(false);setCommandQuery("");
    if(item==="create")setCreateOpen(true);else setPage(item);
  };
  const filtered = Object.entries(pageTitles).filter(([key,title]) => (title+" "+key).toLowerCase().includes(commandQuery.toLowerCase()));

  return <div className="app-shell">
    <RiotRail page={page} onNavigate={setPage} onSwitchboard={()=>setCommandOpen(true)}/>
    <div className="app-main">
      <Topbar repositories={repositories} selectedRepository={selectedRepository} onRepositoryChange={setSelectedRepository} onCommand={()=>setCommandOpen(true)} onSettings={()=>setSettingsOpen(true)}/>
      <div className="screen-heading"><span>OPERATIONS / <b>{pageTitles[page]}</b></span><span className="screen-clock">LOCAL INSTANCE <i/> ACTIVE</span></div>
      {error&&<div className="global-error">{error}</div>}
      {page==="deck"&&<Deck stats={stats} issues={issues} agents={agents} repositories={repositories} events={events} onCreate={()=>setCreateOpen(true)} onStatusChange={updateIssue} onNavigate={setPage}/>}
      {page==="pit"&&<Pit issues={issues} onCreate={()=>setCreateOpen(true)} onStatusChange={updateIssue}/>}
      {page==="arena"&&<Arena agents={agents} agentRuns={agentRuns} repositories={repositories} issues={issues} onRefresh={refresh}/>}
      {page==="git"&&<Git repositories={repositories} onAddRepository={addRepository} onRefresh={refresh}/>}
      {page==="war-room"&&<WarRoom projects={projects} milestones={milestones} onCreateProject={createProject} onCreateMilestone={createMilestone} onMilestoneStatus={updateMilestone}/>}
      {page==="noise"&&<Noise events={events}/>}
      <footer className="app-footer"><span>ROCKSOUL - DX <b>0.1.0</b></span><span>YOUR MACHINE / YOUR CREW / YOUR RULES</span><span>LOCAL FIRST <i/></span></footer>
    </div>
    {createOpen&&<CreateIssueDialog onClose={()=>setCreateOpen(false)} onCreate={createIssue}/>}
    {settingsOpen&&<SettingsDialog agents={agents} onClose={()=>setSettingsOpen(false)} onRefresh={refresh}/>}
    {commandOpen&&<div className="command-backdrop" onMouseDown={e=>e.target===e.currentTarget&&setCommandOpen(false)}><div className="command-panel"><div className="command-search"><Search/><input autoFocus value={commandQuery} onChange={e=>setCommandQuery(e.target.value)} placeholder="WHERE TO, TROUBLEMAKER?"/><kbd>ESC</kbd><button className="icon-button" onClick={()=>setCommandOpen(false)}><X size={17}/></button></div>
      {filtered.map(([key,title])=><button className="command-option" key={key} onClick={()=>runCommand(key)}><span>{title}</span><kbd>↵</kbd></button>)}
      <button className="command-option create-option" onClick={()=>runCommand("create")}><span>+ CREATE NEW CHAOS</span><kbd><Command size={12}/> N</kbd></button>
      <div className="command-hint">COMMAND DECK / LOCAL ACTIONS ONLY</div></div></div>}
  </div>;
}
