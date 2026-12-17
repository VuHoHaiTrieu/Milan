import { describe, expect, it } from "vitest";
import { readArchive, writeArchive, type ArchivedChat } from "./archiveStorage";

const sample: ArchivedChat = { id: "12345678-1234-1234-1234-123456789abc", savedAt: 10, turns: [{ question: "Fixture question", answer: "Fixture answer" }] };

function fixture(initial?: string) {
  let record = initial ?? null;
  return {
    getItem: () => record,
    setItem: (_key: string, value: string) => { record = value; },
    removeItem: () => { record = null; },
  };
}

describe("local chat archive", () => {
  it("round-trips a bounded copy with a version and expires it on access", () => {
    const local = fixture();
    writeArchive(local, [sample]);
    expect(JSON.parse(local.getItem() ?? "").version).toBe(2);
    expect(readArchive(local, sample.savedAt + 1)).toEqual([sample]);
    expect(readArchive(local, sample.savedAt + 30 * 86_400_000)).toEqual([]);
    expect(local.getItem()).toBeNull();
  });
  it("rejects an unknown version without overwriting the stored record", () => {
    const raw = '{"version":3,"chats":[]}';
    const local = fixture(raw);
    expect(() => readArchive(local, 10)).toThrow("archive_invalid");
    expect(local.getItem()).toBe(raw);
  });
  it("continues to read v1 conversations and upgrades a renamed copy on save", () => {
    const raw = JSON.stringify({ version: 1, chats: [sample] });
    const local = fixture(raw);
    expect(readArchive(local, 11)).toEqual([sample]);
    expect(local.getItem()).toBe(raw);
    writeArchive(local, [{ ...sample, title: "Kế hoạch thử nghiệm" }]);
    expect(readArchive(local, 11)[0].title).toBe("Kế hoạch thử nghiệm");
    expect(JSON.parse(local.getItem() ?? "").version).toBe(2);
  });
  it("rejects invalid or over-budget data", () => {
    const local = fixture();
    expect(() => writeArchive(local, [{ ...sample, turns: [{ question: "A", answer: "ệ".repeat(1500) }] }])).toThrow("archive_invalid");
    expect(local.getItem()).toBeNull();
  });
});
