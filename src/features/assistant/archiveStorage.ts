const key = "milan.assistant.archive.v1";
const retentionMs = 30 * 24 * 60 * 60 * 1000;
const rawLimit = 240_000;
export const archiveLimit = 8;

export type ArchivedTurn = { question: string; answer: string };
export type ArchivedChat = { id: string; savedAt: number; title?: string; turns: ArchivedTurn[] };

export function validArchiveTitle(title: string): boolean {
  return title === title.trim() && Boolean(title) && title.length <= 80 && !/\p{Cc}/u.test(title);
}

function validTurn(value: unknown): value is ArchivedTurn {
  if (!value || typeof value !== "object") return false;
  const { question, answer } = value as Partial<ArchivedTurn>;
  const bytes = new TextEncoder();
  return typeof question === "string" && Boolean(question.trim()) && bytes.encode(question).length <= 1024
    && typeof answer === "string" && Boolean(answer.trim()) && bytes.encode(answer).length <= 4096;
}

function validChat(value: unknown): value is ArchivedChat {
  if (!value || typeof value !== "object") return false;
  const { id, savedAt, title, turns } = value as Partial<ArchivedChat>;
  return typeof id === "string" && /^[a-f0-9-]{36}$/i.test(id)
    && typeof savedAt === "number" && Number.isSafeInteger(savedAt) && savedAt > 0
    && (title === undefined || (typeof title === "string" && validArchiveTitle(title)))
    && Array.isArray(turns) && turns.length > 0 && turns.length <= 12 && turns.every(validTurn);
}

type LocalArchive = Pick<Storage, "getItem" | "setItem" | "removeItem">;

export function readArchive(storage: LocalArchive, now = Date.now()): ArchivedChat[] {
  const raw = storage.getItem(key);
  if (raw === null) return [];
  if (raw.length > rawLimit) throw new Error("archive_invalid");
  const record: unknown = JSON.parse(raw);
  if (!record || typeof record !== "object") throw new Error("archive_invalid");
  const { version, chats } = record as { version?: unknown; chats?: unknown };
  if ((version !== 1 && version !== 2) || !Array.isArray(chats) || chats.length > archiveLimit || !chats.every(validChat)
    || new Set(chats.map(chat => chat.id)).size !== chats.length) throw new Error("archive_invalid");
  const current = chats.filter(chat => chat.savedAt > now - retentionMs);
  if (current.length !== chats.length) writeArchive(storage, current);
  return current;
}

export function writeArchive(storage: LocalArchive, chats: ArchivedChat[]) {
  if (chats.length > archiveLimit || !chats.every(validChat)) throw new Error("archive_invalid");
  if (chats.length === 0) {
    storage.removeItem(key);
    return;
  }
  const record = JSON.stringify({ version: 2, chats });
  if (record.length > rawLimit) throw new Error("archive_full");
  storage.setItem(key, record);
}
