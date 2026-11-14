import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

import { invoke } from "@tauri-apps/api/core";
import { call, isDesktop } from "./api";

const storage = new Map();

beforeEach(() => {
  storage.clear();
  vi.stubGlobal("localStorage", {
    getItem: key => storage.get(key) ?? null,
    setItem: (key, value) => storage.set(key, String(value)),
    removeItem: key => storage.delete(key),
  });
  vi.stubGlobal("window", {});
  vi.stubGlobal("crypto", { randomUUID: vi.fn(() => "test-uuid") });
  vi.clearAllMocks();
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("ROCKSOUL desktop bridge", () => {
  it("detects the native Tauri runtime without assuming a browser preview is desktop", () => {
    expect(isDesktop()).toBe(false);
    window.__TAURI_INTERNALS__ = {};
    expect(isDesktop()).toBe(true);
  });

  it("forwards native commands and arguments through Tauri IPC", async () => {
    window.__TAURI_INTERNALS__ = {};
    invoke.mockResolvedValueOnce([{ id: "codex" }]);

    await expect(call("list_agents", { includeDisabled: true })).resolves.toEqual([{ id: "codex" }]);
    expect(invoke).toHaveBeenCalledWith("list_agents", { includeDisabled: true });
  });
});

describe("ROCKSOUL browser-preview workflow", () => {
  it("persists a newly created issue and its activity event", async () => {
    const issue = await call("create_issue", {
      title: "Ship the desktop build",
      description: "Verify the native package",
      priority: "P1",
    });

    expect(issue).toMatchObject({
      id: "test-uuid",
      issue_key: "DX-001",
      title: "Ship the desktop build",
      description: "Verify the native package",
      priority: "P1",
      status: "open",
    });
    expect(JSON.parse(storage.get("rocksoul:issues"))).toEqual([issue]);
    expect(JSON.parse(storage.get("rocksoul:events"))[0].message)
      .toContain("Created DX-001");
  });

  it("allocates preview issue keys from the highest existing number", async () => {
    storage.set("rocksoul:issues", JSON.stringify([
      { id: "old-1", issue_key: "DX-001" },
      { id: "old-3", issue_key: "DX-003" },
    ]));

    const issue = await call("create_issue", { title: "Continue after a numbering gap" });
    expect(issue.issue_key).toBe("DX-004");
  });

  it("updates an issue status in persisted preview data", async () => {
    await call("create_issue", { title: "Run QA" });

    const updated = await call("set_issue_status", {
      issueId: "test-uuid",
      status: "review",
    });

    expect(updated).toMatchObject({ id: "test-uuid", status: "review" });
    expect(JSON.parse(storage.get("rocksoul:issues"))[0].status).toBe("review");
  });

  it("requires an existing project before creating a milestone", async () => {
    await expect(call("create_milestone", {
      projectId: "missing",
      title: "Release candidate",
    })).rejects.toThrow("Select an existing project.");

    await call("create_project", { name: "ROCKSOUL DX" });
    const milestone = await call("create_milestone", {
      projectId: "test-uuid",
      title: "Release candidate",
      dueAt: "2026-12-01",
    });

    expect(milestone).toMatchObject({
      project_id: "test-uuid",
      project_name: "ROCKSOUL DX",
      title: "Release candidate",
      due_at: "2026-12-01",
      status: "planned",
    });
  });
});
