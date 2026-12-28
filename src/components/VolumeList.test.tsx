import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { DeviceSnapshot } from "../app/device";
import VolumeList from "./VolumeList";

const internalVolume: DeviceSnapshot["storage"][number] = {
  name: { value: "Internal storage", status: "available", reason: null },
  mountPoint: { value: null, status: "unavailable", reason: null },
  totalBytes: { value: 1024, status: "available", reason: null },
  availableBytes: { value: 512, status: "available", reason: null },
};

describe("VolumeList", () => {
  it.each([["vi", "Bộ nhớ trong"], ["en", "Internal storage"]] as const)(
    "shows Android internal capacity in %s",
    (language, label) => {
      const html = renderToStaticMarkup(<VolumeList volumes={[internalVolume]} language={language} android />);
      expect(html).toContain(label);
      expect(html).toContain('value="50"');
    },
  );

  it("keeps the Windows drive name and mount visible", () => {
    const windowsVolume: DeviceSnapshot["storage"][number] = {
      ...internalVolume,
      name: { value: "Data", status: "available", reason: null },
      mountPoint: { value: "D:\\", status: "available", reason: null },
    };
    expect(renderToStaticMarkup(<VolumeList volumes={[windowsVolume]} language="en" />)).toContain("Data · D:\\");
  });
});
