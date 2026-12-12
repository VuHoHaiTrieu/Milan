import { describe, expect, it } from "vitest";
import type { ProcessInfo } from "../../app/device";
import { filterAndSortProcesses } from "./ProcessExplorer";

const metric = <T,>(value: T | null, status: "available" | "unavailable" = value === null ? "unavailable" : "available") => ({ value, status, reason: null });
const process = (identity: string, pid: number, name: string | null, cpu: number | null, memory: number | null): ProcessInfo => ({ identity, pid, name: metric(name), startTimeSeconds: metric(100), cpuUsagePercent: metric(cpu), memoryBytes: metric(memory) });

describe("Process Explorer collection helpers", () => {
  it("filters by process name and preserves identity", () => {
    expect(filterAndSortProcesses([process("pid:1:start:10", 1, "Milan", 2, 10), process("pid:2:start:20", 2, "Other", 1, 20)], "milan", "name").map(item => item.identity)).toEqual(["pid:1:start:10"]);
  });
  it("sorts known memory before missing memory", () => {
    expect(filterAndSortProcesses([process("a", 1, "A", null, null), process("b", 2, "B", null, 100)], "", "memory").map(item => item.pid)).toEqual([2, 1]);
  });
  it("supports empty results without fabricating metrics", () => {
    const result = filterAndSortProcesses([process("a", 1, null, null, null)], "missing", "cpu");
    expect(result).toHaveLength(0);
    expect(filterAndSortProcesses([process("a", 1, null, null, null)], "", "cpu")[0]?.cpuUsagePercent.value).toBeNull();
  });
});
