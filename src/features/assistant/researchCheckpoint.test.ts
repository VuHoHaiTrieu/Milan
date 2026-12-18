import { describe, expect, it } from "vitest";
import { readResearchCheckpoint, writeResearchCheckpoint, type ResearchCheckpoint } from "./researchCheckpoint";

function memoryStore() {
  const items = new Map<string, string>();
  return { items, getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => { items.set(key, value); },
    removeItem: (key: string) => { items.delete(key); } };
}

const now = Date.UTC(2026, 11, 18);
const task: ResearchCheckpoint = {
  id: "9bd9c506-ab3f-448d-8739-498ddeaf9c3e",
  question: "TLS handshake authentication",
  urls: [8446, 9000].map(value => `https://www.rfc-editor.org/rfc/rfc${value}.txt`) as [string,string],
  createdAt: now,
  phase: "running",
};

describe("persistent RFC task", () => {
  it("retains an interrupted plan without persisting authorization", () => {
    const storage = memoryStore();
    const forgedTask = { ...task, approvalId: "test-only-id", destination: "C:\\private" };
    writeResearchCheckpoint(storage, forgedTask);
    expect(readResearchCheckpoint(storage, now + 1)).toEqual(task);
    expect([...storage.items.values()][0]).not.toMatch(/approvalId|destination/);
    expect(readResearchCheckpoint(storage, now + 31 * 86400000)).toBeNull();
    expect(storage.items.size).toBe(0);
  });

  it("persists only bound result evidence and strips the ephemeral export ID", () => {
    const storage = memoryStore();
    const comparison = { reportId: "example", sharedTerms: [], sources: task.urls.map(url => ({
      url, title: null, published: null, retrievedAtMs: now + 1, error: null,
      passages: [{ firstLine: 7, lastLine: 8, text: "Fixture", terms: ["tls"] }],
    })) };
    const finished: ResearchCheckpoint = { ...task, phase: "complete", result: {
      id: task.id, question: task.question, savedAt: now + 1, comparison,
    } };
    writeResearchCheckpoint(storage, finished);
    expect(readResearchCheckpoint(storage, now + 2)?.result?.comparison).not.toHaveProperty("reportId");
    expect(() => writeResearchCheckpoint(storage, { ...finished, question: "Other question" })).toThrow("research_checkpoint_invalid");
    expect(() => writeResearchCheckpoint(storage, { ...task, urls: ["https://example.org/rfc/rfc8446.txt",task.urls[1]] })).toThrow("research_checkpoint_invalid");
  });
});
