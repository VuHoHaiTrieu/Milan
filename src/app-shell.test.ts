import { describe, expect, it } from "vitest";
import { APP_NAME, CURRENT_PHASE } from "./app/metadata";
import { selectedCandidateSummary, shouldAcceptOverviewResponse, shouldPollOverview } from "./App";

describe("Milan app shell metadata", () => {
  it("exposes the confirmed product identity and phase", () => {
    expect(APP_NAME).toBe("Milan");
    expect(CURRENT_PHASE).toBe("Phase 1");
  });
  it("polls the system snapshot only while Overview is visible", () => {
    expect(shouldPollOverview("overview")).toBe(true);
    expect(shouldPollOverview("resources")).toBe(false);
    expect(shouldPollOverview("storage")).toBe(false);
    expect(shouldPollOverview("applications")).toBe(false);
    expect(shouldPollOverview("battery")).toBe(false);
    expect(shouldPollOverview("optimization")).toBe(false);
  });
  it("keeps unknown candidate sizes out of known-byte totals", () => {
    expect(selectedCandidateSummary([
      { candidateId: "a", ruleId: "r", scopeId: "s", relativePath: "a", logicalSizeBytes: 10, classification: "x", risk: "low", reason: "fixture", targetIdentity: "a" },
      { candidateId: "b", ruleId: "r", scopeId: "s", relativePath: "b", logicalSizeBytes: null, classification: "x", risk: "low", reason: "fixture", targetIdentity: "b" },
    ])).toEqual({ knownBytes: 10, unknownCount: 1 });
  });
  it("rejects stale or disposed overview responses", () => {
    expect(shouldAcceptOverviewResponse(2, 1, true)).toBe(false);
    expect(shouldAcceptOverviewResponse(2, 2, false)).toBe(false);
    expect(shouldAcceptOverviewResponse(2, 2, true)).toBe(true);
  });
  it("accepts the active response after an effect replay keeps its sequence", () => {
    expect(shouldAcceptOverviewResponse(1, 1, true)).toBe(true);
  });
});
