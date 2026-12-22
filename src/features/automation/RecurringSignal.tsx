import { useCallback, useEffect, useRef, useState } from "react";
import type { ActivityAction, ActivityOutcome } from "../../app/activity";
import { getOrCreateSharedRequest, withTimeout } from "../../app/asyncRequest";
import { evaluateMilanSignal, type SignalCondition, type SignalKind, type SignalObservation } from "../../app/device";
import { formatTimestamp } from "../../app/format";
import { Badge, Button } from "../../components/atlas";
import { startResourcePolling } from "../resources/resourcePolling";
import { parseCondition, validThreshold } from "./signalDraft";

const scheduleKey = "milan.automation.recurring-read.v1";
const intervals = [1, 15, 60] as const;
type Interval = typeof intervals[number];
type Outcome = "matched" | "clear" | "unavailable";
type Schedule = {
  version: 1;
  condition: SignalCondition;
  minutes: Interval;
  nextAtMs: number;
  lastAtMs: number | null;
  lastOutcome: Outcome | null;
};

function timestamp(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value > 0 && value <= 8.64e15;
}

export function parseSchedule(raw: string | null): Schedule | null {
  if (!raw || raw.length > 512) return null;
  try {
    const value: unknown = JSON.parse(raw);
    if (!value || typeof value !== "object" || Object.keys(value).length !== 6 ||
        !("version" in value) || value.version !== 1 ||
        !("condition" in value) || !("minutes" in value) ||
        !("nextAtMs" in value) || !timestamp(value.nextAtMs) ||
        !("lastAtMs" in value) || !(value.lastAtMs === null || timestamp(value.lastAtMs)) ||
        !("lastOutcome" in value) ||
        !(value.lastOutcome === null || value.lastOutcome === "matched" ||
          value.lastOutcome === "clear" || value.lastOutcome === "unavailable") ||
        (value.lastAtMs === null) !== (value.lastOutcome === null)) return null;
    const condition = parseCondition(value.condition);
    const minutes = intervals.find(interval => interval === value.minutes);
    return condition && minutes ? {
      version: 1, condition, minutes, nextAtMs: value.nextAtMs,
      lastAtMs: value.lastAtMs, lastOutcome: value.lastOutcome,
    } : null;
  } catch {
    return null;
  }
}

export function reserveDueSchedule(schedule: Schedule, now: number): Schedule | null {
  if (now < schedule.nextAtMs) return null;
  return { ...schedule, nextAtMs: now + schedule.minutes * 60_000 };
}

function readSchedule(): Schedule | null {
  try {
    return parseSchedule(window.localStorage.getItem(scheduleKey));
  } catch {
    return null;
  }
}

export default function RecurringSignal({ condition, conditionLabels, language, monitoringPaused, onActivity }: {
  condition: SignalCondition;
  conditionLabels: Record<SignalKind, string>;
  language: "vi" | "en";
  monitoringPaused: boolean;
  onActivity: (action: ActivityAction, outcome: ActivityOutcome) => void;
}) {
  const vi = language === "vi";
  const [schedule, setSchedule] = useState(readSchedule);
  const live = useRef(schedule);
  const native = useRef<Promise<SignalObservation> | null>(null);
  const revoking = useRef(false);
  const [minutes, setMinutes] = useState<Interval>(15);
  const [busy, setBusy] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<"save" | "revoke" | null>(null);
  const active = schedule !== null;
  const supported = navigator.locks !== undefined;

  const showSchedule = useCallback((next: Schedule | null) => {
    live.current = next;
    setSchedule(next);
  }, []);

  const write = useCallback((next: Schedule | null) => {
    if (next) window.localStorage.setItem(scheduleKey, JSON.stringify(next));
    else window.localStorage.removeItem(scheduleKey);
    showSchedule(next);
    setError(null);
  }, [showSchedule]);

  const changeSchedule = async (kind: "save" | "revoke") => {
    if (kind === "revoke") {
      revoking.current = true;
      showSchedule(null);
    }
    setSaving(true);
    try {
      const change = () => {
        if (kind === "revoke") {
          write(null);
          revoking.current = false;
          onActivity("scheduledCheck", "revoked");
          return;
        }
        const stored = parseSchedule(window.localStorage.getItem(scheduleKey));
        write(stored ?? {
          version: 1, condition, minutes, nextAtMs: Date.now() + minutes * 60_000,
          lastAtMs: null, lastOutcome: null,
        });
      };
      if (supported) await navigator.locks.request(scheduleKey, { signal: AbortSignal.timeout(2000) }, change);
      else if (kind === "revoke") change();
    } catch {
      setError(kind);
    } finally {
      setSaving(false);
    }
  };

  const readDue = useCallback(async (stopped: () => boolean) => {
    if (!live.current || native.current || revoking.current || document.visibilityState !== "visible") return;
    let started = false;
    try {
      const sample = await navigator.locks.request(scheduleKey, { ifAvailable: true }, lock => {
        if (!lock || stopped() || native.current || revoking.current || document.visibilityState !== "visible") return null;
        const stored = parseSchedule(window.localStorage.getItem(scheduleKey));
        const reserved = stored && reserveDueSchedule(stored, Date.now());
        if (!reserved) {
          showSchedule(stored);
          return null;
        }
        write(reserved);
        started = true;
        setBusy(true);
        const request = getOrCreateSharedRequest(native, () => evaluateMilanSignal(reserved.condition));
        return { reserved, request };
      });
      if (!sample) return;
      const lastOutcome = await withTimeout(sample.request, 10_000).then<Outcome, Outcome>(
        reading => reading.matched === null ? "unavailable" : reading.matched ? "matched" : "clear",
        () => "unavailable",
      );
      await navigator.locks.request(scheduleKey, { signal: AbortSignal.timeout(2000) }, () => {
        if (revoking.current || window.localStorage.getItem(scheduleKey) !== JSON.stringify(sample.reserved)) return;
        write({ ...sample.reserved, lastAtMs: Date.now(), lastOutcome });
        onActivity("scheduledCheck", lastOutcome);
      });
    } catch {
      if (!revoking.current) setError("save");
    } finally {
      if (started) setBusy(false);
    }
  }, [onActivity, showSchedule, write]);

  useEffect(() => {
    const sync = (event: StorageEvent) => {
      if ((event.key === scheduleKey || event.key === null) && !revoking.current) showSchedule(readSchedule());
    };
    window.addEventListener("storage", sync);
    return () => window.removeEventListener("storage", sync);
  }, [showSchedule]);

  useEffect(() => {
    if (!active || monitoringPaused || !supported) return;
    let stopped = false;
    const stop = startResourcePolling(() => readDue(() => stopped), 10_000, false);
    return () => {
      stopped = true;
      stop();
    };
  }, [active, monitoringPaused, readDue, supported]);

  const description = (value: SignalCondition) => `${conditionLabels[value.kind]} ${value.threshold}%`;
  return <section className="atlas-card recurring-signal" aria-labelledby="recurring-signal-title">
    <div className="panel-heading">
      <h2 id="recurring-signal-title">{vi ? "Kiểm tra định kỳ" : "Scheduled check"}</h2>
      {schedule && <Badge state={monitoringPaused || !supported ? "neutral" : "good"}>
        {monitoringPaused || !supported ? (vi ? "Tạm dừng" : "Paused") : (vi ? "Đã bật" : "Enabled")}
      </Badge>}
    </div>
    <p>{vi ? "Milan ghi kết quả đọc vào Hoạt động khi cửa sổ đang hiển thị. Lịch đã bật tiếp tục khi mở lại Milan." : "Milan records results in Activity while its window is visible. An enabled schedule resumes when Milan reopens."}</p>
    {saving && <p role="status">{vi ? "Đang cập nhật lịch…" : "Updating schedule…"}</p>}
    {!supported && <p role="status">{vi ? "Môi trường này chưa hỗ trợ lưu lịch kiểm tra an toàn." : "This environment cannot safely coordinate scheduled checks."}</p>}
    <p dir="auto">{description(schedule?.condition ?? condition)}</p>
    {schedule ? <>
      <p>{vi ? `Mỗi ${schedule.minutes} phút` : `Every ${schedule.minutes} min`} · {vi ? "Lượt tới" : "Next check"}{" "}
        <time dateTime={new Date(schedule.nextAtMs).toISOString()}>{formatTimestamp(schedule.nextAtMs, language)}</time>
      </p>
      {schedule.lastAtMs !== null && <p role="status">{vi ? "Lượt gần nhất" : "Last check"}{" "}
        <time dateTime={new Date(schedule.lastAtMs).toISOString()}>{formatTimestamp(schedule.lastAtMs, language)}</time> · {
          schedule.lastOutcome === "matched" ? (vi ? "Đạt điều kiện" : "Condition met")
          : schedule.lastOutcome === "clear" ? (vi ? "Chưa đạt điều kiện" : "Condition not met")
          : (vi ? "Thiếu dữ liệu" : "Evidence unavailable")
        }
      </p>}
      {busy && <p role="status">{vi ? "Đang đọc mẫu…" : "Reading a sample…"}</p>}
      <Button disabled={saving} onClick={() => void changeSchedule("revoke")}>{vi ? "Tắt và xóa lịch" : "Disable and remove schedule"}</Button>
    </> : <>
      <div className="automation-fields">
        <label>{vi ? "Khoảng cách (phút)" : "Interval (minutes)"}
          <select value={minutes} onChange={event => {
            const interval = intervals.find(value => value === Number(event.target.value));
            if (interval) setMinutes(interval);
          }}>{intervals.map(interval => <option key={interval} value={interval}>{interval}</option>)}</select>
        </label>
      </div>
      <Button tone="primary" disabled={!supported || busy || saving || error === "revoke" || !validThreshold(condition.kind, condition.threshold)}
        onClick={() => void changeSchedule("save")}>{vi ? "Lưu và bật lịch" : "Save and enable schedule"}</Button>
    </>}
    {error && <div role="alert" className="notice error">
      {error === "revoke" ? <>
        {vi ? "Đã dừng trong phiên này. Chưa xóa được lịch đã lưu." : "Stopped for this session. The saved schedule could not be removed."}
        <Button disabled={saving} onClick={() => void changeSchedule("revoke")}>{vi ? "Thử xóa lại" : "Try removing again"}</Button>
      </> : (vi ? "Milan không lưu được trạng thái lịch." : "Milan could not save the schedule.")}
    </div>}
  </section>;
}
