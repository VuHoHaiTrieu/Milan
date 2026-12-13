import { describe, expect, it } from "vitest";
import { batteryHistoryBarHeight, batteryMetricText } from "./BatteryCenter";

describe("Battery Center metric presentation", () => {
  it("does not turn unavailable metrics into zero", () => {
    expect(batteryMetricText({ value: null, status: "unavailable" }, "Unavailable")).toBe("Unavailable");
  });

  it("formats an available battery percentage", () => {
    expect(batteryMetricText({ value: 87.4, status: "available" }, "Unavailable", value => `${value.toFixed(0)}%`)).toBe("87%");
  });

  it("preserves partial or unsupported coverage as unavailable text", () => {
    expect(batteryMetricText({ value: null, status: "partiallySupported" }, "Not reported")).toBe("Not reported");
    expect(batteryMetricText({ value: null, status: "unsupported" }, "Unsupported")).toBe("Unsupported");
  });

  it("does not render unavailable history as a fake zero-height value", () => {
    expect(batteryHistoryBarHeight({ value: null, status: "unavailable" })).toBeNull();
    expect(batteryHistoryBarHeight({ value: -5, status: "available" })).toBe(0);
    expect(batteryHistoryBarHeight({ value: 140, status: "available" })).toBe(100);
  });
});
