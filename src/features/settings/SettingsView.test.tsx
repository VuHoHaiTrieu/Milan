import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import SettingsView from "./SettingsView";

describe("Settings and privacy view", () => {
  it("renders bilingual local-only, read-only boundaries", () => {
    const html = renderToStaticMarkup(<SettingsView preferences={{ language: "en", theme: "system" }} onChange={() => undefined} onClearHistory={async () => true} />);
    expect(html).toContain("Settings and privacy");
    expect(html).toContain("processes device data locally");
    expect(html).toContain("no user-file delete, move, shell");
    expect(html).toContain("Aggregate snapshot history retains at most 20");
    expect(html).toContain("Clear snapshot history");
  });
});
