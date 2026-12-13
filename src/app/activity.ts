export type ActivityAction = "appearance" | "language" | "monitoring" | "assistant" | "signal";
export type ActivityOutcome = "applied" | "declined" | "unavailable" | "completed" | "cancelled" | "blocked" | "matched" | "clear" | "revoked";
export type ActivityEntry = { action: ActivityAction; outcome: ActivityOutcome; at: number };

export function recordActivity(entries: readonly ActivityEntry[], entry: ActivityEntry): ActivityEntry[] {
  return [entry, ...entries].slice(0, 40);
}
