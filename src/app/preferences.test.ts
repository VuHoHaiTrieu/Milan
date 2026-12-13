import { describe, expect, it } from "vitest";
import { DEFAULT_PREFERENCES, parsePreferences } from "./preferences";

describe("preferences", () => {
  it("fails closed for malformed or unknown persisted values", () => {
    expect(parsePreferences("not-json")).toEqual(DEFAULT_PREFERENCES);
    expect(parsePreferences(JSON.stringify({ language: "fr", theme: "high-contrast" }))).toEqual(DEFAULT_PREFERENCES);
  });

  it("preserves only the supported language and theme values", () => {
    expect(parsePreferences(JSON.stringify({ language: "en", theme: "dark", extra: "ignored" }))).toEqual({ language: "en", theme: "dark" });
  });
});
