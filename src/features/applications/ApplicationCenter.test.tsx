import { describe, expect, it } from "vitest";
import { filterAndSortApplications } from "./ApplicationCenter";
import type { ApplicationInfo } from "../../app/device";

const item = (identity: string, name: string | null, version: string | null, size: number | null): ApplicationInfo => ({ identity, name: { value: name, status: name ? "available" : "unavailable", reason: null }, version: { value: version, status: version ? "available" : "unavailable", reason: null }, publisher: { value: null, status: "unavailable", reason: null }, installedSizeBytes: { value: size, status: size === null ? "unavailable" : "available", reason: null }, source: "fixture" });

describe("Application Center collection helpers", () => {
  it("searches identity and sorts by name", () => {
    const result = filterAndSortApplications([item("com.zed", "Zed", "1", 10), item("com.alpha", "Alpha", "2", 20)], "com.zed", "name");
    expect(result.map(value => value.identity)).toEqual(["com.zed"]);
  });
  it("sorts known sizes before unknown sizes", () => {
    const result = filterAndSortApplications([item("unknown", "Unknown", null, null), item("large", "Large", null, 100)], "", "size");
    expect(result.map(value => value.identity)).toEqual(["large", "unknown"]);
  });
  it("excludes a stale value when the size is unavailable", () => {
    const stale = item("stale", "Stale", null, 500);
    stale.installedSizeBytes.status = "unavailable";
    const usable = item("known", "Known", null, 50);
    expect(filterAndSortApplications([stale, usable], "", "size")).toEqual([usable, stale]);
  });
  it("preserves distinct identities with the same display name", () => {
    const result = filterAndSortApplications([item("one", "Same", "1", 1), item("two", "Same", "2", 1)], "same", "name");
    expect(result).toHaveLength(2);
  });
});
