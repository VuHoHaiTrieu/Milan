import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import SettingsView from "./SettingsView";

describe("Settings and privacy view", () => {
  it("renders session-local preferences, an unverified AI status and scoped history clearing", () => {
    const html = renderToStaticMarkup(<SettingsView preferences={{ language: "en", theme: "system" }} onChange={() => undefined} onClearHistory={async () => true} />);
    expect(html).toContain("Milan processes data on your device");
    expect(html).toContain("Checking availability");
    expect(html).not.toContain("Qwen");
    expect(html).toContain("Milan retains up to 20 scan summaries");
    expect(html).toContain("Clear scan history");
  });
});
