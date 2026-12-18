import { rfcDocumentUrl, validateArchivedResearch, type ArchivedResearch } from "./researchArchive";

const key = "milan.assistant.rfc-task.v1";
const retentionMs = 30 * 24 * 60 * 60 * 1000;
type Store = Pick<Storage, "getItem" | "setItem" | "removeItem">;

export interface ResearchCheckpoint {
  id: string;
  createdAt: number;
  question: string;
  urls: [string, string];
  phase: "ready" | "running" | "interrupted" | "complete";
  result?: ArchivedResearch;
}

function validated(value: ResearchCheckpoint): ResearchCheckpoint {
  if (!value || typeof value.id !== "string" || !/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(value.id)
    || !Number.isSafeInteger(value.createdAt) || value.createdAt <= 0
    || typeof value.question !== "string" || !value.question.trim()
    || new TextEncoder().encode(value.question).length > 512 || /[\x00-\x1f\x7f]/.test(value.question)
    || !Array.isArray(value.urls) || value.urls.length !== 2 || value.urls[0] === value.urls[1]
    || !value.urls.every(url => typeof url === "string" && rfcDocumentUrl.test(url))
    || !["ready", "running", "interrupted", "complete"].includes(value.phase)) {
    throw new Error("research_checkpoint_invalid");
  }
  const task: ResearchCheckpoint = { id: value.id, createdAt: value.createdAt, question: value.question, urls: value.urls, phase: value.phase };
  if (value.phase === "complete") {
    if (!value.result) throw new Error("research_checkpoint_invalid");
    const result = validateArchivedResearch(value.result);
    if (result.id !== value.id || result.savedAt < value.createdAt || result.question !== value.question
      || result.comparison.sources.some((source, index) => source.url !== value.urls[index])) {
      throw new Error("research_checkpoint_invalid");
    }
    task.result = result;
  }
  return task;
}

export function readResearchCheckpoint(storage: Store, now = Date.now()): ResearchCheckpoint | null {
  const raw = storage.getItem(key);
  if (!raw) return null;
  if (raw.length > 16_000) throw new Error("research_checkpoint_invalid");
  const task = validated(JSON.parse(raw) as ResearchCheckpoint);
  if (task.createdAt <= now - retentionMs || task.createdAt > now) {
    storage.removeItem(key);
    return null;
  }
  return task;
}

export function writeResearchCheckpoint(storage: Store, task: ResearchCheckpoint | null) {
  if (!task) {
    storage.removeItem(key);
    return;
  }
  storage.setItem(key, JSON.stringify(validated(task)));
}
