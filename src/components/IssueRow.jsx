import { ArrowUpRight, Circle, Clock3 } from "lucide-react";

const priorityClass = { P0: "p0", P1: "p1", P2: "p2", P3: "p3" };
const statusLabel = { open: "OPEN", blocked: "BLOCKED", running: "RUNNING", review: "REVIEW", done: "DONE", closed: "CLOSED" };

export default function IssueRow({ issue, compact = false, onStatusChange }) {
  return <article className={`issue-row ${compact ? "compact" : ""}`}>
    <span className="issue-key">{issue.issue_key}</span>
    <div className="issue-main"><strong>{issue.title}</strong><small>{issue.repository_name || issue.assignee || "UNASSIGNED"} <span>·</span> {new Date(issue.updated_at || Date.now()).toLocaleDateString()}</small></div>
    <span className={`priority-tag ${priorityClass[issue.priority] || "p2"}`}>{issue.priority}</span>
    <label className={`status-tag ${issue.status}`}><Circle size={7} fill="currentColor"/><select aria-label={`Status for ${issue.issue_key}`} value={issue.status} onChange={e => onStatusChange?.(issue.id, e.target.value)}>
      {Object.entries(statusLabel).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
    </select></label>
    {!compact && <button className="row-action" aria-label={`Open ${issue.issue_key}`}><ArrowUpRight size={16}/></button>}
    {compact && <Clock3 size={14} className="row-clock"/>}
  </article>;
}
