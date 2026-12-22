import { describe, expect, it } from "vitest";
import { admitSignal, parseSignalDraft } from "./AutomationView";
import { parseStartupDraft } from "./StartupCheck";
import { parseSchedule, reserveDueSchedule } from "./RecurringSignal";
import { recordActivity, type ActivityEntry } from "../../app/activity";

describe("session automation", () => {
  it("restores only a startup reminder and rejects persisted authorizations", () => {
    expect(parseStartupDraft("health")).toBe("health");
    expect(parseStartupDraft("report")).toBe("report");
    expect(parseStartupDraft('{"kind":"report","authorized":true}')).toBe("off");
    expect(parseStartupDraft(null)).toBe("off");
  });
  const initial = { lastSample: 0, lastNotice: null, streak: 0 };
  it("accepts only a bounded condition and rejects stored grants", () => {
    expect(parseSignalDraft('{"kind":"batteryLow","threshold":25}')).toEqual({ kind: "batteryLow", threshold: 25 });
    for (const raw of ['{"kind":"batteryLow","threshold":100}', '{"kind":"batteryLow","threshold":25,"authorized":true}',
      '{"kind":"runCommand","threshold":25}', "}", " ".repeat(257)]) {
      expect(parseSignalDraft(raw)).toEqual({ kind: "memoryHigh", threshold: 85 });
    }
  });
  it("requires two fresh matching samples and does not duplicate a sustained signal", () => {
    const one = admitSignal(initial, { collectedAtMs: 10_000, matched: true });
    expect(one.notify).toBe(false);
    expect(admitSignal(one.next, { collectedAtMs: 10_000, matched: true }).notify).toBe(false);
    const two = admitSignal(one.next, { collectedAtMs: 20_000, matched: true });
    expect(two.notify).toBe(true);
    expect(admitSignal(two.next, { collectedAtMs: 50_000, matched: true }).notify).toBe(false);
  });

  it("breaks a streak when evidence becomes unavailable and enforces cooldown", () => {
    const start = { lastSample: 10_000, lastNotice: 10_000, streak: 2 };
    const gap = admitSignal(start, { collectedAtMs: 12_000, matched: null });
    const one = admitSignal(gap.next, { collectedAtMs: 15_000, matched: true });
    const two = admitSignal(one.next, { collectedAtMs: 19_000, matched: true });
    expect(gap.next.streak).toBe(0);
    expect(two.notify).toBe(false);
  });

  it("retains only the latest 40 minimal event records", () => {
    const result = Array.from({ length: 47 }).reduce<ActivityEntry[]>((events, _, at) =>
      recordActivity(events, { action: "signal", outcome: "matched", at }), []);
    expect(result).toHaveLength(40);
    expect(result[0]?.at).toBe(46);
    expect(result[result.length - 1]?.at).toBe(7);
  });
});

describe("scheduled read", () => {
  const draft = {
    version: 1, condition: { kind: "memoryHigh", threshold: 85 }, minutes: 1,
    nextAtMs: 60_000, lastAtMs: null, lastOutcome: null,
  };

  it("restores a bounded read and rejects extra authority or invalid receipts", () => {
    expect(parseSchedule(JSON.stringify(draft))).toEqual(draft);
    for (const overrides of [
      { execute: true },
      { condition: { ...draft.condition, path: "D:/private" } },
      { condition: { kind: "delete", threshold: 85 } },
      { minutes: 0 },
      { nextAtMs: 9e15 },
      { lastOutcome: "matched" },
      { lastAtMs: 30_000, lastOutcome: "completed" },
    ]) expect(parseSchedule(JSON.stringify({ ...draft, ...overrides }))).toBeNull();
  });

  it("takes one overdue sample and schedules from now without replaying missed minutes", () => {
    const schedule = parseSchedule(JSON.stringify(draft));
    if (!schedule) throw new Error("Invalid fixture");
    expect(reserveDueSchedule(schedule, 59_999)).toBeNull();
    const reserved = reserveDueSchedule(schedule, 720_000);
    expect(reserved?.nextAtMs).toBe(780_000);
    if (!reserved) throw new Error("Missing reservation");
    expect(reserveDueSchedule(reserved, 720_000)).toBeNull();
    expect(schedule.nextAtMs).toBe(60_000);
  });
});
