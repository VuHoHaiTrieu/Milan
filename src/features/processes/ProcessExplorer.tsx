import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { getProcessReport, type Metric, type ProcessInfo, type ProcessReport } from "../../app/device";
import { presentCapabilityStatus } from "../../app/presentation";
import { formatBytes } from "../../app/format";
import { Button, Dialog, EmptyState, Pagination } from "../../components/atlas";
import { startResourcePolling, shouldAcceptResourceResponse } from "../resources/resourcePolling";

type Language = "vi" | "en";
type SortKey = "name" | "cpu" | "memory" | "pid";
const labels = {
  vi: { search: "Tìm tiến trình", refresh: "Làm mới", pause: "Tạm dừng", resume: "Tiếp tục", loading: "Đang đọc tiến trình…", error: "Không thể đọc danh sách tiến trình.", empty: "Không có tiến trình phù hợp.", unsupported: "Nền tảng này không cung cấp danh sách tiến trình hệ thống.", count: "Đã quan sát", returned: "Hiển thị", truncated: "Kết quả bị giới hạn ở 200 tiến trình", updated: "Cập nhật", details: "Chi tiết tiến trình", name: "Tên", pid: "PID", cpu: "CPU", memory: "RAM", identity: "Định danh", coverage: "độ phủ", unavailable: "Chưa khả dụng", sort: "Sắp xếp", close: "Đóng" },
  en: { search: "Search processes", refresh: "Refresh", pause: "Pause", resume: "Resume", loading: "Reading processes…", error: "Unable to read process list.", empty: "No matching processes.", unsupported: "This platform does not provide a system process list.", count: "Observed", returned: "Shown", truncated: "Results are bounded to 200 processes", updated: "Updated", details: "Process details", name: "Name", pid: "PID", cpu: "CPU", memory: "Memory", identity: "Identity", coverage: "coverage", unavailable: "Unavailable", sort: "Sort", close: "Close" },
} as const;

function metricText<T>(metric: Metric<T>, unavailable: string, render: (value: T) => string = String): string {
  return metric.status === "available" && metric.value !== null ? render(metric.value) : unavailable;
}

export default function ProcessExplorer({ language, paused, onPause }: {
  language: Language; paused: boolean; onPause: (value: boolean) => void;
}) {
  const t = labels[language];
  const [report, setReport] = useState<ProcessReport | null>(null);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<SortKey>("memory");
  const [page, setPage] = useState(0);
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
    alive.current = true;
    const stop = startResourcePolling(poll, 5000, paused);
    return () => { alive.current = false; stop(); };
  }, [paused, poll]);
  const rows = useMemo(() => {
    return filterAndSortProcesses(report?.processes ?? [], query, sort);
  }, [query, report, sort]);
  const unsupported = report?.status === "unsupported";
  const title = language === "vi" ? "Tiến trình" : "Process Explorer";
  const pageSize = 15;
  const pages = Math.max(1, Math.ceil(rows.length / pageSize));
  const current = Math.min(page, pages - 1);
  return <section className="process-explorer atlas-card" aria-labelledby="process-heading">
    <div className="process-toolbar"><div><h2 id="process-heading">{title}</h2>
      <small>{report ? `${t.count} ${report.observedCount} · ${t.returned} ${report.returnedCount}` : t.loading}</small>{report?.truncated && <small>{t.truncated}</small>}</div>
      <div className="process-actions"><input value={query} onChange={event => { setQuery(event.target.value); setPage(0); }} placeholder={t.search} aria-label={t.search} disabled={unsupported} />
        <select value={sort} onChange={event => { setSort(event.target.value as SortKey); setPage(0); }} aria-label={t.sort} disabled={unsupported}><option value="name">{t.name}</option><option value="cpu">{t.cpu}</option><option value="memory">{t.memory}</option><option value="pid">{t.pid}</option></select>
        {paused && <Button onClick={() => onPause(false)}>{t.resume}</Button>}<Button onClick={() => void poll()} disabled={loading}>{t.refresh}</Button></div></div>
    {error && <div className="notice error" role="alert">{t.error}</div>}
    {unsupported ? <div className="notice">{t.unsupported}</div> : <>
      {report && <div className="process-coverage"><span>{report.capabilities[0] ? presentCapabilityStatus(report.capabilities[0].status, language) : t.unavailable}</span>
        {report.coveragePercent.status === "available" && <span>{metricText(report.coveragePercent, t.unavailable)}% {t.coverage}</span>}</div>}
      {rows.length === 0 ? <EmptyState icon="resources" title={report ? t.empty : (error ? t.error : t.loading)} /> : <>
        <div className="process-table-wrap"><table className="process-table"><thead><tr><th scope="col">{t.name}</th><th scope="col">{t.pid}</th><th scope="col">{t.cpu}</th><th scope="col">{t.memory}</th></tr></thead>
          <tbody>{rows.slice(current * pageSize, (current + 1) * pageSize).map(process => <tr key={process.identity}>
            <td><Button tone="quiet" onClick={() => setSelected(process)}>{metricText(process.name, t.unavailable)}</Button></td><td>{process.pid}</td>
            <td>{metricText(process.cpuUsagePercent, "—", value => `${value.toFixed(1)}%`)}</td><td>{metricText(process.memoryBytes, "—", formatBytes)}</td>
          </tr>)}</tbody></table></div><Pagination page={current} pages={pages} count={rows.length} language={language} onPage={setPage} />
      </>}
      {selected && <Dialog label={t.details} closeLabel={t.close} onClose={() => setSelected(null)}><dl className="detail-facts">
        <dt>{t.name}</dt><dd>{metricText(selected.name, t.unavailable)}</dd><dt>{t.pid}</dt><dd>{selected.pid}</dd>
        <dt>{t.cpu}</dt><dd>{metricText(selected.cpuUsagePercent, t.unavailable, value => `${value.toFixed(1)}%`)}</dd>
        <dt>{t.memory}</dt><dd>{metricText(selected.memoryBytes, t.unavailable, formatBytes)}</dd></dl>
        <details><summary>{t.identity}</summary><code className="break-value">{selected.identity}</code></details></Dialog>}
    </>}
    {report && <small className="process-updated">{t.updated}: {new Date(Number(report.collectedAtMs)).toLocaleString(language)}</small>}
  </section>;
}

export function filterAndSortProcesses(processes: ProcessInfo[], query: string, sort: SortKey): ProcessInfo[] {
  const normalized = query.trim().toLocaleLowerCase();
  const filtered = processes.filter(process => metricText(process.name, "").toLocaleLowerCase().includes(normalized) || String(process.pid) === normalized);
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
