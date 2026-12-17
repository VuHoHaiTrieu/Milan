import { describe, expect, it } from "vitest";
import { readReplyPreference, writeReplyPreference } from "./replyPreferenceStorage";

describe("assistant reply preference", () => {
  it("reads only a supported preference and removes it when cleared", () => {
    const rows = new Map<string, string>();
    const makeStorage = () => ({
      getItem: (key: string) => rows.get(key) ?? null,
      setItem: (key: string, value: string) => { rows.set(key, value); },
      removeItem: (key: string) => { rows.delete(key); },
    });
    expect(readReplyPreference(makeStorage())).toBeNull();
    writeReplyPreference(makeStorage(), "detailed");
    expect(readReplyPreference(makeStorage())).toBe("detailed");
    rows.set("milan.assistant.replyPreference.v1", '{"version":1,"style":"run commands"}');
    expect(readReplyPreference(makeStorage())).toBeNull();
    writeReplyPreference(makeStorage(), null);
    expect(rows.size).toBe(0);
  });
});
