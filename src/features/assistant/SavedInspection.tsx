import { useState } from "react";
import type { AssistantResponse, SavedDeviceRead } from "../../app/device";
import { Button } from "../../components/atlas";

const key = "milan.assistant.saved-inspection.v1";
const readings = ["cpu", "memory", "capacity", "battery"] as const satisfies readonly SavedDeviceRead[];
const actionReads: Record<string, SavedDeviceRead | undefined> = {
  "system.cpu.read": "cpu",
  "system.memory.read": "memory",
  "system.storage.read": "capacity",
  "system.battery.read": "battery",
};
const names = {
  vi: { cpu: "CPU", memory: "RAM", capacity: "Dung lượng ổ đĩa", battery: "Pin" },
  en: { cpu: "CPU", memory: "Memory", capacity: "Disk capacity", battery: "Battery" },
} as const;

function validReads(values: readonly unknown[]): values is SavedDeviceRead[] {
  return values.length > 0 && values.length <= readings.length && new Set(values).size === values.length
    && values.every(value => readings.some(reading => value === reading));
}

export function parseInspection(raw: string | null): SavedDeviceRead[] | null {
  if (!raw || raw.length > 128) return null;
  try {
    const value: unknown = JSON.parse(raw);
    if (typeof value !== "object" || value === null || Object.keys(value).length !== 2 ||
        !("version" in value) || value.version !== 1 || !("readings" in value) ||
        !Array.isArray(value.readings) || !validReads(value.readings)) return null;
    return value.readings;
  } catch {
    return null;
  }
}

export function inspectionFromResponse(response: AssistantResponse | undefined): SavedDeviceRead[] | null {
  if (!response || response.disposition !== "planned" || response.chat || response.rfcDraft || response.calculation) return null;
  if (response.steps.some(step => step.status !== "completed" || (step.collectedAtMs ?? 0) <= 0 ||
      !step.evidence.length || step.preview || step.nativePreview || step.taskPreview)) return null;
  const result = response.steps.map(step => actionReads[step.actionId]);
  return validReads(result) ? result : null;
}

function readInspection(): SavedDeviceRead[] | null {
  try {
    return parseInspection(window.localStorage.getItem(key));
  } catch {
    return null;
  }
}

export default function SavedInspection({ language, disabled, response, onReplay }: {
  language: "vi" | "en";
  disabled: boolean;
  response: AssistantResponse | undefined;
  onReplay: (readings: readonly SavedDeviceRead[]) => void;
}) {
  const vi = language === "vi";
  const [saved, setSaved] = useState(readInspection);
  const [error, setError] = useState(false);
  const candidate = inspectionFromResponse(response);
  const same = candidate?.length === saved?.length && candidate?.every((value, index) => value === saved?.[index]);

  function update(next: SavedDeviceRead[] | null) {
    try {
      if (next) window.localStorage.setItem(key, JSON.stringify({ version: 1, readings: next }));
      else window.localStorage.removeItem(key);
      setSaved(next);
      setError(false);
    } catch {
      setError(true);
    }
  }

  if (!saved && !candidate && !error) return null;
  const list = (items: readonly SavedDeviceRead[]) => <ol>{items.map(item => <li key={item}>{names[language][item]}</li>)}</ol>;
  return <details className="assistant-disclosure assistant-public-search atlas-card assistant-saved-inspection">
    <summary>{vi ? "Quy trình kiểm tra thiết bị" : "Device inspection workflow"}</summary>
    {saved && <>
      <p>{vi ? "Các bước sẽ đọc lại dữ liệu hiện tại khi bạn chạy." : "The steps read current device data when you run them."}</p>
      {list(saved)}
      <div className="button-row">
        <Button tone="primary" disabled={disabled} onClick={() => onReplay(saved)}>{vi ? "Chạy lại kiểm tra" : "Run inspection again"}</Button>
        <Button disabled={disabled} onClick={() => update(null)}>{vi ? "Xóa quy trình đã lưu" : "Remove saved workflow"}</Button>
      </div>
    </>}
    {candidate && !same && <>
      <p>{vi ? "Các bước chỉ đọc từ kết quả vừa kiểm tra" : "Read steps from the latest result"}</p>
      {list(candidate)}
      <Button disabled={disabled} onClick={() => update(candidate)}>
        {saved ? (vi ? "Thay quy trình đã lưu" : "Replace saved workflow") : (vi ? "Lưu các bước kiểm tra" : "Save inspection steps")}
      </Button>
    </>}
    {error && <p role="alert">{vi ? "Milan không cập nhật được quy trình đã lưu." : "Milan could not update the saved workflow."}</p>}
  </details>;
}
