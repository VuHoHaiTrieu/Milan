import { useEffect, useRef, useState } from "react";
import { withTimeout } from "../../app/asyncRequest";
import type { ActivityAction, ActivityOutcome } from "../../app/activity";
import { getDiagnosticReport, getHealthAssessment, type DiagnosticReport } from "../../app/device";

type Language = "vi" | "en";
type Draft = "health" | "report" | "off";
const key = "milan.automation.startup.v1";

export function parseStartupDraft(value: string | null): Draft {
  return value === "health" || value === "report" ? value : "off";
}

function readDraft(): Draft {
  try {
    return parseStartupDraft(window.localStorage.getItem(key));
  } catch {
    return "off";
  }
}

const copy = {
  vi: {
    label: "Nhắc khi mở Milan", off: "Tắt", health: "Kiểm tra thiết bị", report: "Tạo báo cáo chẩn đoán",
    consent: "Xác nhận trước khi đọc dữ liệu thiết bị trong phiên này.",
    run: "Chạy một lần", skip: "Bỏ qua phiên này", working: "Đang thu thập dữ liệu…",
    ready: "Đã thu thập dữ liệu thiết bị", failed: "Chưa đọc được dữ liệu. Có thể thử lại sau 30 giây.",
    saveFailed: "Không lưu được lựa chọn.", coverage: "Độ phủ", findings: "mục cần xem",
    view: "Xem báo cáo",
  },
  en: {
    label: "Reminder when Milan opens", off: "Off", health: "Check device health", report: "Create a diagnostic report",
    consent: "Confirm before Milan reads device data for this session.",
    run: "Run once", skip: "Skip this session", working: "Collecting device data…",
    ready: "Device data collected", failed: "The check failed. You can retry after 30 seconds.",
    saveFailed: "Milan could not save your selection.", coverage: "Coverage", findings: "findings to review",
    view: "View report",
  },
} as const;

export function StartupCheckSetting({ language, onChange }: { language: Language; onChange?: () => void }) {
  const t = copy[language];
  const [draft, setDraft] = useState(readDraft);
  const [error, setError] = useState(false);
  return <>
    <div className="automation-fields"><label>
      {t.label}
      <select value={draft} onChange={event => {
        const value = parseStartupDraft(event.target.value);
        try {
          window.localStorage.setItem(key, value);
          setDraft(value);
          setError(false);
          onChange?.();
        } catch { setError(true); }
      }}>
        <option value="off">{t.off}</option>
        <option value="health">{t.health}</option>
        <option value="report">{t.report}</option>
      </select>
    </label></div>
    {error && <p role="alert">{t.saveFailed}</p>}
  </>;
}

type Result = { coverage: number; findings: number; report?: DiagnosticReport };
export default function StartupCheck({ active, language, onActivity, onReport }: {
  active: boolean;
  language: Language;
  onActivity: (action: ActivityAction, outcome: ActivityOutcome) => void;
  onReport: (report: DiagnosticReport) => void;
}) {
  // Capture a draft at boot. Editing the draft affects the next launch.
  const [draft] = useState(readDraft);
  const [skipped, setSkipped] = useState(false);
  const [busy, setBusy] = useState(false);
  const [retryAt, setRetryAt] = useState<number | null>(null);
  const [error, setError] = useState(false);
  const [result, setResult] = useState<Result | null>(null);
  const pending = useRef(false);
  const alive = useRef(false);
  const t = copy[language];

  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);
  useEffect(() => {
    if (retryAt === null) return;
    const timer = window.setTimeout(() => setRetryAt(null), Math.max(0, retryAt - performance.now()));
    return () => window.clearTimeout(timer);
  }, [retryAt]);

  if (draft === "off" || skipped) return null;

  async function run() {
    if (draft === "off" || pending.current || skipped || retryAt !== null || result) return;
    pending.current = true;
    setBusy(true);
    setError(false);
    const read = (async () => {
      if (draft === "report") {
        const report = await getDiagnosticReport();
        return { health: report.health, report };
      }
      const health = await getHealthAssessment();
      return { health, report: undefined };
    })();
    try {
      const { health, report } = await withTimeout(read, 15_000);
      if (alive.current) {
        setResult({ coverage: health.coveragePercent, findings: health.findings.length, report });
        onActivity("startupCheck", health.coveragePercent === 0 ? "unavailable"
          : health.coveragePercent < 100 ? "partial" : "completed");
      }
    } catch {
      if (alive.current) {
        setError(true);
        setRetryAt(performance.now() + 30_000);
        onActivity("startupCheck", "unavailable");
      }
    } finally {
      // The client deadline never authorizes another collector while the first runs.
      void read.then(release, release);
    }
    function release() {
      pending.current = false;
      if (alive.current) setBusy(false);
    }
  }

  return <section className="panel settings-panel" hidden={!active} aria-labelledby="startup-check-heading">
    <h2 id="startup-check-heading">{t[draft]}</h2>
    {result ? <p role="status">{t.ready} · {t.coverage} {result.coverage}% · {result.findings} {t.findings}</p>
      : <p>{t.consent}</p>}
    <div className="settings-actions">
      {!result && <button type="button" disabled={busy || retryAt !== null} onClick={() => void run()}>{t.run}</button>}
      {result?.report && <button type="button" onClick={() => { if (result.report) onReport(result.report); }}>{t.view}</button>}
      {!result && <button type="button" disabled={busy} onClick={() => {
        setSkipped(true);
        onActivity("startupCheck", "declined");
      }}>{t.skip}</button>}
    </div>
    {error ? <p role="alert">{t.failed}</p> : busy && <p role="status">{t.working}</p>}
  </section>;
}
