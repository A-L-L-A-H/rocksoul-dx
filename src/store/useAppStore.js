import { create } from "zustand";
import { call } from "../lib/api";

export const useAppStore = create((set, get) => ({
  page: "deck",
  loading: false,
  error: "",
  stats: { active: 0, blocked: 0, running: 0, review: 0 },
  issues: [],
  repositories: [],
  agents: [],
  agentRuns: [],
  projects: [],
  milestones: [],
  events: [],
  selectedRepository: "",
  setPage: (page) => set({ page }),
  setSelectedRepository: (selectedRepository) => set({ selectedRepository }),
  refresh: async () => {
    set({ loading: true, error: "" });
    try {
      const dashboard = await call("get_dashboard");
      const [projects, agents, agentRuns, milestones] = await Promise.all([call("list_projects"), call("list_agents"), call("list_agent_runs"), call("list_milestones")]);
      set({
        stats: dashboard?.stats ?? { active: 0, blocked: 0, running: 0, review: 0 },
        issues: dashboard?.issues ?? [],
        repositories: dashboard?.repositories ?? [],
        agents: agents ?? dashboard?.agents ?? [],
        agentRuns: agentRuns ?? [],
        projects: projects ?? [],
        milestones: milestones ?? [],
        events: dashboard?.events ?? [],
        selectedRepository: get().selectedRepository || dashboard?.repositories?.[0]?.id || "",
        loading: false,
      });
    } catch (error) {
      set({ loading: false, error: error instanceof Error ? error.message : String(error) });
    }
  },
  createIssue: async (payload) => {
    await call("create_issue", payload);
    await get().refresh();
  },
  updateIssue: async (issueId, status) => {
    await call("set_issue_status", { issueId, status });
    await get().refresh();
  },
  createProject: async (payload) => {
    await call("create_project", payload);
    await get().refresh();
  },
  createMilestone: async (payload) => {
    await call("create_milestone", payload);
    await get().refresh();
  },
  updateMilestone: async (milestoneId, status) => {
    await call("set_milestone_status", { milestoneId, status });
    await get().refresh();
  },
  addRepository: async (path) => {
    await call("add_repository", { path });
    await get().refresh();
  },
}));
