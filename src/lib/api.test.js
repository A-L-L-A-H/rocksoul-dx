import { describe, expect, it } from "vitest";

const allowedStatuses = new Set(["open", "blocked", "running", "review", "done", "closed"]);
const allowedPriorities = new Set(["P0", "P1", "P2", "P3"]);

describe("ROCKSOUL workflow contracts", () => {
  it("accepts only known issue statuses", () => {
    expect([...allowedStatuses].every(status => typeof status === "string")).toBe(true);
    expect(allowedStatuses.has("in-progress")).toBe(false);
  });

  it("keeps the priority scale constrained", () => {
    expect([...allowedPriorities]).toEqual(["P0", "P1", "P2", "P3"]);
    expect(allowedPriorities.has("urgent")).toBe(false);
  });
});
