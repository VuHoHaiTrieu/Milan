import type { RfcComparison, SourcePassage } from "../../app/device";

export const rfcDocumentUrl = /^https:\/\/www\.rfc-editor\.org\/rfc\/rfc[1-9][0-9]{0,4}\.txt$/;
export const researchArchiveLimit = 5;
const key = "milan.assistant.research.v1";
const retention = 30 * 24 * 60 * 60 * 1000;
const storageLimit = 40_000;
type ArchiveStore = Pick<Storage, "getItem" | "setItem" | "removeItem">;
export interface ArchivedResearch {
  id: string;
  savedAt: number;
  question: string;
  comparison: Omit<RfcComparison, "reportId">;
}

function passage(value: SourcePassage): SourcePassage {
  const { firstLine, lastLine, text, terms } = value;
  if (!Number.isSafeInteger(firstLine) || !Number.isSafeInteger(lastLine)
    || firstLine < 1 || lastLine < firstLine
    || typeof text !== "string" || text.length > 480 || !text.trim()
    || !validTerms(terms)) throw new Error("research_archive_invalid");
  return { firstLine, lastLine, text, terms };
}

function validTerms(items: unknown): items is string[] {
  return Array.isArray(items) && items.length <= 96 && items.every(item => typeof item === "string" && item.length > 0 && item.length <= 480);
}

export function validateArchivedResearch(entry: ArchivedResearch): ArchivedResearch {
  const { id, savedAt, question, comparison } = entry;
  if (typeof id !== "string" || !/^[a-f\d-]{36}$/i.test(id)
    || !Number.isSafeInteger(savedAt) || savedAt <= 0
    || typeof question !== "string" || !question.trim() || question.length > 512
    || !Array.isArray(comparison?.sources) || comparison.sources.length !== 2
    || !validTerms(comparison.sharedTerms)) throw new Error("research_archive_invalid");
  const sources = comparison.sources.map(source => {
    const { url, title, published, error, retrievedAtMs, passages } = source;
    if (typeof url !== "string" || !rfcDocumentUrl.test(url)
      || (title !== null && (typeof title !== "string" || title.length > 360))
      || (published !== null && (typeof published !== "string" || !/^\d{4}-(0[1-9]|1[0-2])$/.test(published)))
      || (error !== null && (typeof error !== "string" || error.length > 60))
      || (retrievedAtMs !== null && (!Number.isSafeInteger(retrievedAtMs) || retrievedAtMs <= 0))
      || !Array.isArray(passages) || passages.length > 2) throw new Error("research_archive_invalid");
    return { url, title, published, error, retrievedAtMs, passages: passages.map(passage) };
  });
  if (sources[0].url === sources[1].url) throw new Error("research_archive_invalid");
  return { id, savedAt, question, comparison: { sharedTerms: comparison.sharedTerms, sources } };
}

export function readResearchArchive(storage: ArchiveStore, now = Date.now()): ArchivedResearch[] {
  const raw = storage.getItem(key);
  if (!raw) return [];
  if (raw.length > storageLimit) throw new Error("research_archive_invalid");
  const record = JSON.parse(raw) as { version?: unknown; entries?: ArchivedResearch[] };
  if (!record || record.version !== 1 || !Array.isArray(record.entries) || record.entries.length > researchArchiveLimit) {
    throw new Error("research_archive_invalid");
  }
  const entries = record.entries.map(validateArchivedResearch);
  if (new Set(entries.map(item => item.id)).size !== entries.length) throw new Error("research_archive_invalid");
  const current = entries.filter(entry => entry.savedAt > now - retention && entry.savedAt <= now);
  if (entries.length !== current.length) writeResearchArchive(storage, current);
  return current;
}

export function writeResearchArchive(storage: ArchiveStore, entries: ArchivedResearch[]) {
  if (!entries.length) {
    storage.removeItem(key);
    return;
  }
  if (entries.length > researchArchiveLimit) throw new Error("research_archive_full");
  const stored = JSON.stringify({ version: 1, entries: entries.map(validateArchivedResearch) });
  if (stored.length > storageLimit) throw new Error("research_archive_full");
  storage.setItem(key, stored);
}
