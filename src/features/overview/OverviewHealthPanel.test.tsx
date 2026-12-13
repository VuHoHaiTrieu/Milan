import { describe, expect, it } from "vitest";
import { healthStatus } from "./OverviewHealthPanel";

describe("Overview health presentation", () => {
  it("keeps insufficient evidence explicit in both languages", () => {
    expect(healthStatus("insufficientData", "vi")).toBe("Thiếu dữ liệu");
    expect(healthStatus("insufficientData", "en")).toBe("Insufficient data");
  });

  it("does not conflate warning and critical states", () => {
    expect(healthStatus("warning", "en")).not.toBe(healthStatus("critical", "en"));
  });
});
