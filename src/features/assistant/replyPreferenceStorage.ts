import type { AssistantReplyStyle } from "../../app/device";

const key = "milan.assistant.replyPreference.v1";
type PreferenceStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;

export function readReplyPreference(storage: PreferenceStorage): AssistantReplyStyle | null {
  const raw = storage.getItem(key);
  if (!raw || raw.length > 192) return null;
  try {
    const data: unknown = JSON.parse(raw);
    if (!data || typeof data !== "object" || !("version" in data) || data.version !== 1 || !("style" in data)) return null;
    return data.style === "brief" || data.style === "detailed" ? data.style : null;
  } catch {
    return null;
  }
}

export function writeReplyPreference(storage: PreferenceStorage, style: AssistantReplyStyle | null) {
  if (!style) storage.removeItem(key);
  else storage.setItem(key, JSON.stringify({ version: 1, style, savedAt: Date.now(), source: "user" }));
}
