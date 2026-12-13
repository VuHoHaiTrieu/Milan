import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getProcessReport, type Metric, type ProcessInfo, type ProcessReport } from "../../app/device";
import { presentCapabilityStatus } from "../../app/presentation";
import { nextResourceDelay, shouldAcceptResourceResponse } from "../resources/resourcePolling";

type Language = "vi" | "en";
type SortKey = "name" | "cpu" | "memory" | "pid";
const labels = {
  vi: { search: "Tìm tiến trình", refresh: "Làm mới", pause: "Tạm dừng", resume: "Tiếp tục", loading: "Đang đọc tiến trình…", error: "Không thể đọc danh sách tiến trình.", empty: "Không có tiến trình phù hợp.", unsupported: "Nền tảng này không cung cấp danh sách tiến trình hệ thống.", count: "Đã quan sát", returned: "Hiển thị", truncated: "Kết quả bị giới hạn ở 200 tiến trình", updated: "Cập nhật", details: "Chi tiết tiến trình", name: "Tên", pid: "PID", cpu: "CPU", memory: "RAM", identity: "Định danh", coverage: "độ phủ", unavailable: "Chưa khả dụng", sort: "Sắp xếp", close: "Đóng" },
  en: { search: "Search processes", refresh: "Refresh", pause: "Pause", resume: "Resume", loading: "Reading processes…", error: "Unable to read process list.", empty: "No matching processes.", unsupported: "This platform does not provide a system process list.", count: "Observed", returned: "Shown", truncated: "Results are bounded to 200 processes", updated: "Updated", details: "Process details", name: "Name", pid: "PID", cpu: "CPU", memory: "Memory", identity: "Identity", coverage: "coverage", unavailable: "Unavailable", sort: "Sort", close: "Close" },
} as const;

function metricText<T>(metric: Metric<T>, unavailable: string, render: (value: T) => string = String): string {
  return metric.status === "available" && metric.value !== null ? render(metric.value) : unavailable;
}

export default function ProcessExplorer({ language }: { language: Language }) {
  const t = labels[language];
  const [report, setReport] = useState<ProcessReport | null>(null);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<SortKey>("memory");
  const [paused, setPaused] = useState(false);
  const [error, setError] = useState(false);
  const [loading, setLoading] = useState(false);
  const [selected, setSelected] = useState<ProcessInfo | null>(null);
  const inFlight = useRef(false);
  const sequence = useRef(0);
  const alive = useRef(true);
  const poll = useCallback(async () => {
    if (inFlight.current || !alive.current) return;
    inFlight.current = true; setLoading(true);
    const current = ++sequence.current;
    try {
      const next = await getProcessReport();
      if (shouldAcceptResourceResponse(current, sequence.current, alive.current)) { setReport(next); setError(false); }
    } catch { if (shouldAcceptResourceResponse(current, sequence.current, alive.current)) setError(true); }
    finally { inFlight.current = false; if (alive.current) setLoading(false); }
  }, []);
  useEffect(() => {
    alive.current = true; let timer: number | undefined;
    const schedule = () => { window.clearTimeout(timer); const delay = nextResourceDelay(5000, document.visibilityState === "visible", paused); if (delay !== null) timer = window.setTimeout(async () => { if (document.visibilityState === "visible") await poll(); schedule(); }, delay); };
    const visibility = () => schedule(); document.addEventListener("visibilitychange", visibility); void poll(); schedule();
    return () => { alive.current = false; sequence.current += 1; window.clearTimeout(timer); document.removeEventListener("visibilitychange", visibility); };
  }, [paused, poll]);
  const rows = useMemo(() => {
    return filterAndSortProcesses(report?.processes ?? [], query, sort);
  }, [query, report, sort]);
  const unsupported = report?.status === "unsupported";
  useEffect(() => {
    if (!selected) return;
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") setSelected(null); };
    document.addEventListener("keydown", closeOnEscape);
    return () => document.removeEventListener("keydown", closeOnEscape);
  }, [selected]);
  return <section className="process-explorer" aria-label={language === "vi" ? "Trình khám phá tiến trình" : "Process Explorer"}>
    <div className="panel process-toolbar"><div><strong>{report ? `${t.count}: ${report.observedCount} · ${t.returned}: ${report.returnedCount}` : t.loading}</strong>{report?.truncated && <small>{t.truncated}</small>}</div><div className="process-actions"><input value={query} onChange={event => setQuery(event.target.value)} placeholder={t.search} aria-label={t.search} disabled={unsupported} /><select value={sort} onChange={event => setSort(event.target.value as SortKey)} aria-label={t.sort} disabled={unsupported}><option value="name">{t.name}</option><option value="cpu">{t.cpu}</option><option value="memory">{t.memory}</option><option value="pid">{t.pid}</option></select><button type="button" onClick={() => setPaused(value => !value)}>{paused ? t.resume : t.pause}</button><button type="button" onClick={() => void poll()} disabled={loading}>{t.refresh}</button></div></div>
    {error && <div className="notice error" role="alert">{t.error}</div>}
    {unsupported ? <div className="notice">{t.unsupported}</div> : <><div className="process-coverage"><span>{report?.capabilities[0] ? presentCapabilityStatus(report.capabilities[0].status, language) : t.unavailable}</span><span>{report ? `${metricText(report.coveragePercent, t.unavailable)}${report.coveragePercent.status === "available" ? "%" : ""} ${t.coverage}` : t.loading}</span>{report?.inaccessibleCount.status !== "available" && <span>{report?.inaccessibleCount.reason ?? t.unavailable}</span>}</div><div className="panel process-table-wrap"><table className="process-table"><thead><tr><th>{t.name}</th><th>{t.pid}</th><th>{t.cpu}</th><th>{t.memory}</th></tr></thead><tbody>{rows.map(process => <tr key={process.identity} onClick={() => setSelected(process)} tabIndex={0} onKeyDown={event => { if (event.key === "Enter") setSelected(process); }}><td>{metricText(process.name, t.unavailable)}</td><td>{process.pid}</td><td>{metricText(process.cpuUsagePercent, t.unavailable, value => `${value.toFixed(1)}%`)}</td><td>{metricText(process.memoryBytes, t.unavailable, value => formatBytes(value))}</td></tr>)}</tbody></table>{rows.length === 0 && <p className="empty-state">{report ? t.empty : t.loading}</p>}</div>{selected && <div className="panel process-details" role="dialog" aria-modal="true" aria-labelledby="process-details-title"><h2 id="process-details-title">{t.details}</h2><p><strong>{t.name}:</strong> {metricText(selected.name, t.unavailable)}</p><p><strong>{t.pid}:</strong> {selected.pid}</p><p><strong>{t.identity}:</strong> <code>{selected.identity}</code></p><p><strong>{t.cpu}:</strong> {metricText(selected.cpuUsagePercent, t.unavailable, value => `${value.toFixed(1)}%`)}</p><p><strong>{t.memory}:</strong> {metricText(selected.memoryBytes, t.unavailable, value => formatBytes(value))}</p><button type="button" onClick={() => setSelected(null)}>{t.close}</button></div>}</>}
    {report && <small className="process-updated">{t.updated}: {new Date(Number(report.collectedAtMs)).toLocaleString(language)}</small>}
  </section>;
}

export function filterAndSortProcesses(processes: ProcessInfo[], query: string, sort: SortKey): ProcessInfo[] {
  const filtered = processes.filter(process => metricText(process.name, "").toLocaleLowerCase().includes(query.trim().toLocaleLowerCase()));
  return filtered.sort((left, right) => compareProcesses(left, right, sort));
}

function compareProcesses(left: ProcessInfo, right: ProcessInfo, sort: SortKey): number {
  if (sort === "name") return metricText(left.name, "").localeCompare(metricText(right.name, ""));
  if (sort === "pid") return left.pid - right.pid;
  const leftValue = sort === "cpu" ? left.cpuUsagePercent.value : left.memoryBytes.value;
  const rightValue = sort === "cpu" ? right.cpuUsagePercent.value : right.memoryBytes.value;
  if (leftValue === null && rightValue === null) return left.pid - right.pid;
  if (leftValue === null) return 1;
  if (rightValue === null) return -1;
  return rightValue - leftValue;
}

function formatBytes(value: number): string {
  if (!Number.isFinite(value) || value < 0) return "Unavailable";
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KiB`;
  if (value < 1024 * 1024 * 1024) return `${(value / (1024 * 1024)).toFixed(1)} MiB`;
  return `${(value / (1024 * 1024 * 1024)).toFixed(1)} GiB`;
}


