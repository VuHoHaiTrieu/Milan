import { describe, expect, it } from "vitest";
import { APP_NAME, CURRENT_PHASE } from "./app/metadata";

describe("Milan app shell metadata", () => {
  it("exposes the confirmed product identity and phase", () => {
    expect(APP_NAME).toBe("Milan");
    expect(CURRENT_PHASE).toBe("Phase 0");
  });
});
