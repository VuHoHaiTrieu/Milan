import { describe, expect, it } from "vitest";
import { APP_NAME, CURRENT_PHASE } from "./app/metadata";
import { shouldPollOverview } from "./App";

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
});
