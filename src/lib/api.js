import { invoke } from "@tauri-apps/api/core";

export const isDesktop = () =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const readMock = (key, fallback) => {
  try { return JSON.parse(localStorage.getItem("rocksoul:" + key)) ?? fallback; }
  catch { return fallback; }
};
const writeMock = (key, value) => localStorage.setItem("rocksoul:" + key, JSON.stringify(value));
const stamp = () => new Date().toISOString();

const mockAgents = [
  { id: "codex", name: "COMMANDER", role: "ORCHESTRATOR", provider: "codex", executable: "codex", available: false, status: "standby", capability: "PLAN / EXECUTE" },
  { id: "claude", name: "BUILDER", role: "IMPLEMENTATION", provider: "claude", executable: "claude", available: false, status: "standby", capability: "BUILD / REFACTOR" },
  { id: "opencode", name: "BUG HUNTER", role: "DEBUGGING", provider: "opencode", executable: "opencode", available: false, status: "standby", capability: "TRACE / REPAIR" },
];

export async function call(command, args = {}) {
  if (isDesktop()) return invoke(command, args);
  const issues = readMock("issues", []);
  const repos = readMock("repositories", []);
  const projects = readMock("projects", []);
  const milestones = readMock("milestones", []);
  const events = readMock("events", []);
  if (command === "get_dashboard") return {
    stats: { active: issues.filter(x => !["done", "closed"].includes(x.status)).length, blocked: issues.filter(x => x.status === "blocked").length, running: 0, review: issues.filter(x => x.status === "review").length },
    issues, repositories: repos, agents: mockAgents, events,
  };
  if (command === "list_issues") return issues;
  if (command === "list_repositories") return repos;
  if (command === "list_projects") return projects;
  if (command === "list_milestones") return milestones;
  if (command === "list_agents") return mockAgents;
  if (command === "list_agent_runs") return [];
  if (command === "list_events") return events;
  if (command === "create_issue") {
    const highestIssueNumber = issues.reduce((highest, issue) => {
      const match = /^DX-(\\d+)$/.exec(issue.issue_key || "");
      return match ? Math.max(highest, Number(match[1])) : highest;
    }, 0);
    const item = { id: crypto.randomUUID(), issue_key: "DX-" + String(highestIssueNumber + 1).padStart(3, "0"), title: args.title, description: args.description || "", priority: args.priority || "P2", status: "open", assignee: "", repository_name: "", updated_at: stamp() };
    writeMock("issues", [item, ...issues]); writeMock("events", [{ id: crypto.randomUUID(), kind: "issue", message: "Created " + item.issue_key + " — " + item.title, created_at: stamp() }, ...events]);
    return item;
  }
  if (command === "set_issue_status") {
    const next = issues.map(x => x.id === args.issueId ? { ...x, status: args.status, updated_at: stamp() } : x);
    writeMock("issues", next); return next.find(x => x.id === args.issueId);
  }
  if (command === "create_project") {
    const item = { id: crypto.randomUUID(), name: args.name, description: args.description || "", status: "active" };
    writeMock("projects", [item, ...projects]); return item;
  }
  if (command === "create_milestone") {
    if (!projects.some(project => project.id === args.projectId)) throw new Error("Select an existing project.");
    const item = { id: crypto.randomUUID(), project_id: args.projectId, project_name: projects.find(project => project.id === args.projectId).name, title: args.title, description: args.description || "", due_at: args.dueAt || null, status: "planned" };
    writeMock("milestones", [item, ...milestones]);
    writeMock("events", [{ id: crypto.randomUUID(), kind: "milestone", message: "Created milestone " + item.title, created_at: stamp() }, ...events]);
    return item;
  }
  if (command === "set_milestone_status") {
    const next = milestones.map(item => item.id === args.milestoneId ? { ...item, status: args.status } : item);
    writeMock("milestones", next);
    const item = next.find(milestone => milestone.id === args.milestoneId);
    if (item) writeMock("events", [{ id: crypto.randomUUID(), kind: "milestone", message: item.title + " moved to " + args.status.toUpperCase(), created_at: stamp() }, ...events]);
    return item;
  }
  if (command === "add_repository") throw new Error("Repository registration is available in the native desktop app.");
  if (command === "git_snapshot") return { name: "Preview repository", branch: "main", status: "Native Git access is available in the desktop app.", commits: [] };
  if (command === "start_agent_run") throw new Error("Agent execution is available in the native desktop app.");
  if (command === "stop_agent_run") return true;
  return null;
}
