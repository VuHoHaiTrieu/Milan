import { describe, expect, it } from "vitest";
import { diagnosticReadErrorMessage, healthStatus } from "./OverviewHealthPanel";

describe("Overview health presentation", () => {
  it("keeps insufficient evidence explicit in both languages", () => {
    expect(healthStatus("insufficientData", "vi")).toBe("Thiếu dữ liệu");
    expect(healthStatus("insufficientData", "en")).toBe("Insufficient data");
  });

  it("does not conflate warning and critical states", () => {
    expect(healthStatus("warning", "en")).not.toBe(healthStatus("critical", "en"));
  });

  it("localizes diagnostic read failures without exposing native errors", () => {
    expect(diagnosticReadErrorMessage("vi")).toContain("Không thể đọc");
    expect(diagnosticReadErrorMessage("en")).toContain("could not be read");
    expect(diagnosticReadErrorMessage("en")).not.toContain("Error:");
  });
});
