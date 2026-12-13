import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import AssistantView, { appendExchange, assistantInputFits } from "./AssistantView";

describe("Milan Assistant", () => {
  it("matches the backend byte limit for multilingual requests", () => {
    expect(assistantInputFits("a".repeat(512))).toBe(true);
    expect(assistantInputFits("ệ".repeat(171))).toBe(false);
  });
  it("keeps only the latest twelve exchanges", () => {
    const response = { schemaVersion: 2 as const, title: "", explanation: "", steps: [] };
    let history: Parameters<typeof appendExchange>[0] = [];
    for (let id = 0; id < 16; id++) history = appendExchange(history, { id, query: "Fixture", response });
    expect(history).toHaveLength(12);
    expect(history[0].id).toBe(15);
    expect(history[11].id).toBe(4);
  });
  it("provides a labeled input and a visible entry point in both languages", () => {
    for (const language of ["vi", "en"] as const) {
      const html = renderToStaticMarkup(<AssistantView active language={language} onNavigate={() => {}} onApply={() => false} onActivity={() => {}} />);
      expect(html).toContain('for="assistant-query"');
      expect(html).toContain('type="submit" disabled=""');
      expect(html).not.toContain("assistant-page\" hidden");
    }
  });
});
