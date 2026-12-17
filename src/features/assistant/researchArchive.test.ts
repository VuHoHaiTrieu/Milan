import { describe, expect, it } from "vitest";
import { readResearchArchive, writeResearchArchive, type ArchivedResearch } from "./researchArchive";

function memoryStore() {
  const entries = new Map<string, string>();
  return {
    entries,
    getItem: (key: string) => entries.get(key) ?? null,
    setItem: (key: string, value: string) => { entries.set(key, value); },
    removeItem: (key: string) => { entries.delete(key); },
  };
}

const now = Date.UTC(2026, 11, 18);
const item: ArchivedResearch = {
  id: "01234567-89ab-cdef-0123-456789abcdef",
  savedAt: now,
  question: "Cache-Control freshness",
  comparison: {
    sharedTerms: ["cache"],
    sources: [9110, 9111].map((id) => ({
      url: `https://www.rfc-editor.org/rfc/rfc${id}.txt`,
      title: `RFC ${id}`, published: "2022-06", retrievedAtMs: now, error: null,
      passages: [{ firstLine: 500, lastLine: 501, text: "Fixture only", terms: ["cache"] }],
    })),
  },
};

describe("RFC comparison archive", () => {
  it("retains evidence but strips a report ID and unknown grants", () => {
    const storage = memoryStore();
    const withGrant = { ...item, comparison: { ...item.comparison, reportId: "not-a-restorable-grant" } };
    writeResearchArchive(storage, [withGrant]);
    expect(readResearchArchive(storage, now)).toEqual([item]);
    expect([...storage.entries.values()][0]).not.toContain("reportId");
  });

  it("expires older comparisons and rejects other origins", () => {
    const storage = memoryStore();
    writeResearchArchive(storage, [item]);
    expect(readResearchArchive(storage, now + 31 * 86400000)).toEqual([]);
    const invalid = structuredClone(item);
    invalid.comparison.sources[0].url = "https://invalid.example/rfc/rfc9110.txt";
    expect(() => writeResearchArchive(storage, [invalid])).toThrow("research_archive_invalid");
  });
});
