import { describe, expect, it } from "vitest";
import { presentApplicationSource, presentAutomationStatus, presentBatteryValue, presentCapabilityStatus, presentSeverity } from "./presentation";

describe("user-facing enum presentation", () => {
  it("localizes platform capability states", () => {
    expect(presentCapabilityStatus("permissionRequired", "vi")).toBe("Cần quyền");
    expect(presentCapabilityStatus("partiallySupported", "en")).toBe("Partially supported");
  });

  it("localizes known battery and source values", () => {
    expect(presentBatteryValue("charging_or_full", "vi")).toBe("Đang sạc hoặc đầy");
    expect(presentApplicationSource("android:PackageManager", "en")).toBe("Android Package Manager");
    expect(presentApplicationSource("HKLM64", "vi")).toBe("Toàn máy (64-bit)");
    expect(presentApplicationSource("HKLM32", "en")).toBe("All users (32-bit)");
    expect(presentApplicationSource("HKCU", "en")).toBe("Current user");
  });

  it("does not hide unknown evidence values", () => {
    expect(presentSeverity("new-severity", "en")).toBe("new-severity");
    expect(presentAutomationStatus("new-status", "vi")).toBe("new-status");
  });
});
