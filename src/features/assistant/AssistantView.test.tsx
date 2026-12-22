import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import AssistantView, { appendExchange, assistantInputFits, assistantOutcome, canSendOnEnter } from "./AssistantView";
import AssistantChatText from "./AssistantChatText";
import { inspectionFromResponse, parseInspection } from "./SavedInspection";
import type { AssistantResponse, AssistantStepStatus } from "../../app/device";

function responseWith(disposition: AssistantResponse["disposition"], ...statuses: AssistantStepStatus[]): AssistantResponse {
  return {
    schemaVersion: 2, disposition, title: "", explanation: "",
    steps: statuses.map(status => ({
      actionId: "fixture", title: "", status, relatedView: null, collectedAtMs: null,
      evidence: [], preview: null, nativePreview: null,
    })),
  };
}

describe("Milan Assistant", () => {
  it("keeps only verified read steps and no authority in a saved inspection", () => {
    const response = responseWith("planned", "completed");
    const reading = { ...response.steps[0], actionId: "system.memory.read", collectedAtMs: 1, evidence: ["Fixture"] };
    expect(inspectionFromResponse({ ...response, steps: [reading] })).toEqual(["memory"]);
    expect(inspectionFromResponse({ ...response, steps: [{ ...reading, status: "partial" }] })).toBeNull();
    expect(inspectionFromResponse({ ...response, steps: [reading, reading] })).toBeNull();
    expect(inspectionFromResponse({
      ...response, steps: [reading, { ...reading, actionId: "applications.launch" }],
    })).toBeNull();
    expect(parseInspection('{"version":1,"readings":["memory","cpu"]}')).toEqual(["memory", "cpu"]);
    expect(parseInspection('{"version":1,"readings":["memory"],"approved":true}')).toBeNull();
    expect(parseInspection('{"version":1,"readings":["launch"]}')).toBeNull();
  });
  it("matches the backend byte limit for multilingual requests", () => {
    expect(assistantInputFits("a".repeat(512))).toBe(true);
    expect(assistantInputFits("ệ".repeat(171))).toBe(false);
    expect(assistantInputFits("ệ".repeat(341), "chat")).toBe(true);
    expect(assistantInputFits("ệ".repeat(342), "chat")).toBe(false);
    expect(assistantInputFits("ệ".repeat(341), "auto")).toBe(true);
  });
  it("keeps only the latest twelve exchanges", () => {
    const response = responseWith("planned");
    let history: Parameters<typeof appendExchange>[0] = [];
    for (let id = 0; id < 16; id++) history = appendExchange(history, { id, query: "Fixture", response });
    expect(history).toHaveLength(12);
    expect(history[0].id).toBe(15);
    expect(history[11].id).toBe(4);
  });
  it("records policy refusal, approval and partial collection without claiming completion", () => {
    expect(assistantOutcome(responseWith("blocked"))).toBe("blocked");
    expect(assistantOutcome(responseWith("clarification"))).toBe("needsReview");
    expect(assistantOutcome(responseWith("planned", "requiresApproval"))).toBe("needsReview");
    expect(assistantOutcome(responseWith("planned", "unavailable", "failed"))).toBe("unavailable");
    expect(assistantOutcome(responseWith("planned", "completed", "failed"))).toBe("partial");
    expect(assistantOutcome(responseWith("planned", "completed", "cancelled"))).toBe("cancelled");
    expect(assistantOutcome(responseWith("planned", "completed"))).toBe("completed");
  });
  it("records a provider rejection, budget stop and cancellation without claiming a complete task", () => {
    const response = responseWith("planned", "completed");
    response.agent = { provider: "localModel", goal: null, notice: "invalidPlan" };
    expect(assistantOutcome(response)).toBe("partial");
    expect(assistantOutcome({ ...response, steps: [] })).toBe("blocked");
    expect(assistantOutcome({ ...response, agent: { ...response.agent, notice: "limit" } })).toBe("partial");
    expect(assistantOutcome({ ...response, agent: { ...response.agent, notice: "stopped" } })).toBe("cancelled");
  });
  it("records completed and interrupted chat separately from tool results", () => {
    const response = responseWith("planned");
    expect(assistantOutcome({ ...response, chat: { status: "complete", text: "Hello" } })).toBe("completed");
    expect(assistantOutcome({ ...response, chat: { status: "partial", text: "Hel" } })).toBe("partial");
    expect(assistantOutcome({ ...response, chat: { status: "stopped", text: "Hel" } })).toBe("cancelled");
    expect(assistantOutcome({ ...response, chat: { status: "needsDevice", text: "Switch to Device" } })).toBe("needsReview");
  });
  it("places device evidence status before unverified model text in both languages", () => {
    const text = "The example app is installed.";
    for (const [language, status] of [
      ["vi", "Lời đáp Chat chưa được đối chiếu với dữ liệu thiết bị."],
      ["en", "Chat text is unverified against device data."],
    ] as const) {
      const html = renderToStaticMarkup(<AssistantChatText text={text} language={language} />);
      expect(html).toContain(status);
      expect(html).toContain(text);
      expect(html.indexOf(status)).toBeLessThan(html.indexOf(text));
    }
  });
  it("uses workflow verification even if a collector reported a completed step", () => {
    const workflow = { taskId: 7, dependsOn: [1], verification: "partial" as const, evidence: [], findings: [] };
    expect(assistantOutcome({ ...responseWith("planned", "completed"), workflow })).toBe("partial");
    expect(assistantOutcome({ ...responseWith("planned", "completed"), workflow: { ...workflow, verification: "missing" } })).toBe("unavailable");
  });
  it("provides a labeled input and a visible entry point in both languages", () => {
    for (const language of ["vi", "en"] as const) {
      const html = renderToStaticMarkup(<AssistantView active language={language} onNavigate={() => {}} onApply={() => false} onActivity={() => {}} useModel={false} onUseModel={() => {}} modelStatus={null} onModelStatus={() => {}} />);
      expect(html).toContain('for="assistant-query"');
      expect(html).toContain('<option value="auto" selected="">');
      expect(html).toContain(language === "vi" ? "Kiểm tra dung lượng còn trống" : "Check available storage");
      expect(html).not.toContain(language === "vi" ? "Đặt bộ đếm giờ" : "Start a timer");
      expect(html).toMatch(/<button type="submit"[^>]+ disabled=""/);
      expect(html).not.toContain("assistant-page\" hidden");
    }
  });
  it("combines chat and device readings without masking either outcome", () => {
    const complete = { status: "complete", text: "RAM holds working data." } as const;
    expect(assistantOutcome({ ...responseWith("planned", "completed"), chat: complete })).toBe("completed");
    expect(assistantOutcome({ ...responseWith("planned", "failed"), chat: complete })).toBe("partial");
    expect(assistantOutcome({ ...responseWith("planned", "cancelled"), chat: complete })).toBe("cancelled");
    expect(assistantOutcome({ ...responseWith("planned", "completed"), chat: { status: "unavailable", text: "" } })).toBe("partial");
  });
  it("reports a calculator receipt as a completed calculation", () => {
    const receipt = { expression: "2 + 3", value: "5", check: { expected: "6", matches: false } };
    expect(assistantOutcome({ ...responseWith("planned"), calculation: receipt })).toBe("completed");
  });
  it("keeps Enter in the composer during Vietnamese IME and Shift+Enter", () => {
    expect(canSendOnEnter("Enter", false, false, 13)).toBe(true);
    expect(canSendOnEnter("Enter", true, false, 13)).toBe(false);
    expect(canSendOnEnter("Enter", false, true, 13)).toBe(false);
    expect(canSendOnEnter("Enter", false, false, 229)).toBe(false);
  });
});
