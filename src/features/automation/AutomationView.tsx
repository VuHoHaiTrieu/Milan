import { useCallback, useEffect, useRef, useState } from "react";
import { getOrCreateSharedRequest, withTimeout } from "../../app/asyncRequest";
import type { ActivityAction, ActivityOutcome } from "../../app/activity";
import { evaluateMilanSignal, type SignalCondition, type SignalKind, type SignalObservation } from "../../app/device";
import { startResourcePolling } from "../resources/resourcePolling";
import { StartupCheckSetting } from "./StartupCheck";
import { AtlasIcon, Badge, Button } from "../../components/atlas";
import { formatTimestamp } from "../../app/format";

const limits = {
  memoryHigh: { initial: 85, min: 60, max: 95 },
  batteryLow: { initial: 20, min: 5, max: 40 },
  storageLow: { initial: 15, min: 5, max: 40 },
} satisfies Record<SignalKind, { initial: number; min: number; max: number }>;
const kinds = Object.keys(limits) as SignalKind[];
const draftKey = "milan.automation.draft.v1";
const defaultDraft: SignalCondition = { kind: "memoryHigh", threshold: limits.memoryHigh.initial };

function validThreshold(kind: SignalKind, threshold: number): boolean {
  return Number.isInteger(threshold) && threshold >= limits[kind].min && threshold <= limits[kind].max;
}

export function parseSignalDraft(raw: string | null): SignalCondition {
  if (!raw || raw.length > 256) return defaultDraft;
  try {
    const value: unknown = JSON.parse(raw);
    if (typeof value === "object" && value !== null && Object.keys(value).length === 2 &&
        "kind" in value && "threshold" in value && typeof value.threshold === "number") {
      const kind = kinds.find(candidate => candidate === value.kind);
      if (kind && validThreshold(kind, value.threshold)) return { kind, threshold: value.threshold };
    }
  } catch {
    return defaultDraft;
  }
  return defaultDraft;
}

function loadDraft(): SignalCondition {
  try {
    return parseSignalDraft(window.localStorage.getItem(draftKey));
  } catch {
    return defaultDraft;
  }
}

type SignalValue = Pick<SignalObservation, "matched" | "collectedAtMs">;
type SignalHistory = { lastSample: number; lastNotice: number | null; streak: number };
const initialSignal: SignalHistory = { lastSample: 0, lastNotice: null, streak: 0 };

export function admitSignal(previous: SignalHistory, observed: SignalValue): { next: SignalHistory; notify: boolean } {
  if (observed.collectedAtMs <= previous.lastSample) return { next: previous, notify: false };
  const streak = observed.matched ? Math.min(2, previous.streak + 1) : 0;
  const cooled = previous.lastNotice === null || observed.collectedAtMs - previous.lastNotice >= 30_000;
  const notify = streak === 2 && previous.streak < 2 && cooled;
  return {
    next: { lastSample: observed.collectedAtMs, lastNotice: notify ? observed.collectedAtMs : previous.lastNotice, streak },
    notify,
  };
}

const copy = {
  vi: {
    heading: "Tự động hóa trong phiên", condition: "Điều kiện", threshold: "Ngưỡng (%)",
    memoryHigh: "RAM sử dụng từ ngưỡng", batteryLow: "Mức pin thấp hơn hoặc bằng ngưỡng",
    storageLow: "Dung lượng trống thấp hơn hoặc bằng ngưỡng",
    description: "Khi quy tắc bật, Milan đọc dữ liệu trong màn hình này mỗi 10 giây và ghi tín hiệu sau hai mẫu liên tiếp khớp.",
    grant: "Bật quy tắc", preview: "Chạy thử một lần", pause: "Tạm dừng", resume: "Tiếp tục",
    revoke: "Thu hồi quy tắc", paused: "Đã tạm dừng", active: "Đang theo dõi", inactive: "Chưa bật",
    reading: "Đang đọc mẫu…", matched: "Đạt điều kiện", clear: "Chưa đạt điều kiện",
    unavailable: "Thiếu dữ liệu", failed: "Không đọc được mẫu. Có thể thử lại.",
    dry: "Kết quả chạy thử", observed: "Mẫu gần nhất", hint: "Chỉ ghi tín hiệu trong mục Hoạt động.",
    draft: "Milan lưu bản nháp trên thiết bị. Mỗi phiên cần bật lại quy tắc.",
    draftError: "Không lưu được bản nháp. Bạn vẫn có thể thử quy tắc trong phiên này.",
  },
  en: {
    heading: "Session automation", condition: "Condition", threshold: "Threshold (%)",
    memoryHigh: "Memory usage at or above the threshold", batteryLow: "Battery at or below the threshold",
    storageLow: "Free storage at or below the threshold",
    description: "When enabled, Milan reads evidence on this screen every 10 seconds and records a signal after two consecutive matching samples.",
    grant: "Enable rule", preview: "Dry run once", pause: "Pause", resume: "Resume", revoke: "Revoke rule",
    paused: "Paused", active: "Watching", inactive: "Disabled", reading: "Reading a sample…",
    matched: "Condition met", clear: "Condition not met", unavailable: "Evidence unavailable",
    failed: "Milan could not read a sample. You can retry.", dry: "Dry-run result",
    observed: "Latest sample", hint: "Signals are recorded in Activity.",
    draft: "Milan saves the draft on this device. Enable the rule again in each session.",
    draftError: "The draft could not be saved. You can still try the rule in this session.",
  },
} as const;

export default function AutomationView({ active, monitoringPaused, language, onActivity, onStartupDraftChange, onOpenActivity }: {
  active: boolean; monitoringPaused: boolean; language: "vi" | "en";
  onActivity: (action: ActivityAction, outcome: ActivityOutcome) => void;
  onStartupDraftChange?: () => void;
  onOpenActivity: () => void;
}) {
  const t = copy[language];
  const vi = language === "vi";
  const [condition, setCondition] = useState(loadDraft);
  const [draftError, setDraftError] = useState(false);
  const [authorized, setAuthorized] = useState(false);
  const [paused, setPaused] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(false);
  const [result, setResult] = useState<{ observation: SignalObservation; dry: boolean } | null>(null);
  const epoch = useRef(0);
  const inFlight = useRef(false);
  const native = useRef<Promise<SignalObservation> | null>(null);
  const streak = useRef(initialSignal);
  const alive = useRef(true);
  const { min, max } = limits[condition.kind];
  const valid = validThreshold(condition.kind, condition.threshold);

  function updateDraft(next: SignalCondition) {
    setCondition(next);
    setResult(null);
    if (!validThreshold(next.kind, next.threshold)) return;
    try {
      window.localStorage.setItem(draftKey, JSON.stringify(next));
      setDraftError(false);
    } catch {
      setDraftError(true);
    }
  }

  useEffect(() => { alive.current = true; return () => { alive.current = false; epoch.current++; }; }, []);

  const sample = useCallback(async (dry: boolean) => {
    if (!valid || inFlight.current || native.current) return;
    const generation = epoch.current;
    inFlight.current = true;
    setBusy(true);
    setError(false);
    try {
      const observation = await withTimeout(getOrCreateSharedRequest(native, () => evaluateMilanSignal(condition)), 10_000);
      if (!alive.current || generation !== epoch.current) return;
      setResult({ observation, dry });
      if (dry) {
        onActivity("signal", observation.matched === null ? "unavailable" : observation.matched ? "matched" : "clear");
      } else {
        const outcome = admitSignal(streak.current, observation);
        streak.current = outcome.next;
        if (outcome.notify) onActivity("signal", "matched");
      }
    } catch {
      if (alive.current && generation === epoch.current) {
        if (!dry) streak.current = { ...streak.current, streak: 0 };
        setError(true);
      }
    } finally {
      inFlight.current = false;
      if (alive.current) setBusy(false);
    }
  }, [condition, onActivity, valid]);

  useEffect(() => {
    if (!active || !authorized || paused || monitoringPaused) return;
    const stop = startResourcePolling(() => sample(false), 10_000, false);
    const invalidateWhileHidden = () => {
      if (document.visibilityState !== "visible") {
        epoch.current++;
        streak.current = { ...streak.current, streak: 0 };
      }
    };
    document.addEventListener("visibilitychange", invalidateWhileHidden);
    return () => {
      stop();
      document.removeEventListener("visibilitychange", invalidateWhileHidden);
      epoch.current++;
      streak.current = { ...streak.current, streak: 0 };
    };
  }, [active, authorized, monitoringPaused, paused, sample]);

  const phase = !authorized ? t.inactive : paused || monitoringPaused ? t.paused : t.active;
  return <section className="automation-editor" hidden={!active} aria-labelledby="automation-heading">
    <header className="page-heading"><h1 id="automation-heading">{t.heading}</h1></header>
    <div className="automation-layout"><section className="atlas-card">
    <div className="panel-heading"><h2>{vi ? "Quy tắc theo dõi" : "Monitoring rule"}</h2><Badge state={authorized && !paused && !monitoringPaused ? "good" : "neutral"}>{phase}</Badge></div>
    <p className="muted">{t.draft}</p>
    {draftError && <p role="alert">{t.draftError}</p>}
    <div className="automation-fields">
      <label>{t.condition}
        <select disabled={authorized || busy} value={condition.kind} onChange={event => {
          const kind = kinds.find(item => item === event.target.value);
          if (kind) updateDraft({ kind, threshold: limits[kind].initial });
        }}>{kinds.map(kind => <option key={kind} value={kind}>{t[kind]}</option>)}</select>
      </label>
      <label>{t.threshold}
        <input type="number" disabled={authorized || busy} min={min} max={max} step="1"
          aria-invalid={!valid} value={condition.threshold}
          onChange={event => updateDraft({ ...condition, threshold: Number(event.target.value) })} />
      </label>
    </div>
    <div className="automation-action"><span className="atlas-tile"><AtlasIcon name="activity"/></span><div><strong>{vi ? "Ghi tín hiệu vào Hoạt động" : "Record a signal in Activity"}</strong><p>{t.description}</p></div></div>
    <div className="button-row">
      <Button disabled={busy || !valid} onClick={() => void sample(true)}>{t.preview}</Button>
      {authorized ? <>
        <Button onClick={() => { epoch.current++; setPaused(!paused); }}>{paused ? t.resume : t.pause}</Button>
        <Button onClick={() => {
          epoch.current++;
          streak.current = initialSignal;
          setAuthorized(false);
          setPaused(false);
          onActivity("signal", "revoked");
        }}>{t.revoke}</Button>
      </> : <Button tone="primary" disabled={!valid || busy} onClick={() => setAuthorized(true)}>{t.grant}</Button>}
    </div>
    </section><div className="automation-side"><section className="atlas-card"><h2>{t.observed}</h2>
      {busy && <p role="status">{t.reading}</p>}{error && <p className="notice error" role="alert">{t.failed}</p>}
      {result ? <div role="status"><Badge>{result.dry ? t.dry : t.observed}</Badge><p>{result.observation.matched === null ? t.unavailable : result.observation.matched ? t.matched : t.clear}
        {result.observation.percent === null ? "" : ` · ${result.observation.percent.toLocaleString(language, { maximumFractionDigits: 1 })}%`}</p><small>{formatTimestamp(Number(result.observation.collectedAtMs), language)}</small></div>
        : <p className="muted">{vi ? "Chưa đọc mẫu trong phiên này." : "No sample has been collected in this session."}</p>}
      <Button onClick={onOpenActivity}>{vi ? "Mở Hoạt động" : "Open Activity"}</Button>
    </section><section className="atlas-card"><h2>{vi ? "Khi mở Milan" : "When Milan opens"}</h2><StartupCheckSetting language={language} onChange={onStartupDraftChange} /></section></div></div>
  </section>;
}
