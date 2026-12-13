import { useCallback, useEffect, useRef, useState } from "react";
import { getResourceReport, type Metric, type ResourceReport } from "../../app/device";
import { ResourceHistoryChart } from "../../components/visualization";
import { startResourcePolling, shouldAcceptResourceResponse } from "./resourcePolling";

const text = { vi: { cpu: "CPU", memory: "RAM", gpu: "GPU", network: "Mạng", unavailable: "Chưa khả dụng", loading: "Đang đọc mẫu…", refresh: "Làm mới" }, en: { cpu: "CPU", memory: "RAM", gpu: "GPU", network: "Network", unavailable: "Unavailable", loading: "Reading sample…", refresh: "Refresh" } };

function metric<T>(item: Metric<T>, fallback: string, render?: (value: T) => string) { return item.status === "available" && item.value !== null ? (render ? render(item.value) : String(item.value)) : fallback; }

export default function ResourceCenter({ language, paused, onPause }: {
  language: "vi" | "en"; paused: boolean; onPause: (value: boolean) => void;
}) {
  const labels = text[language];
  const [report, setReport] = useState<ResourceReport | null>(null);
  const [intervalMs, setIntervalMs] = useState(5000);
  const [error, setError] = useState(false);
  const [polling, setPolling] = useState(false);
  const inFlight = useRef(false); const sequence = useRef(0); const alive = useRef(true);
  const poll = useCallback(async () => { if (inFlight.current || !alive.current) return; inFlight.current = true; setPolling(true); const current = ++sequence.current; try { const next = await getResourceReport(); if (shouldAcceptResourceResponse(current, sequence.current, alive.current)) { setReport(next); setError(false); } } catch { if (shouldAcceptResourceResponse(current, sequence.current, alive.current)) setError(true); } finally { inFlight.current = false; if (alive.current) setPolling(false); } }, []);
  useEffect(() => {
    alive.current = true;
    const stop = startResourcePolling(poll, intervalMs, paused);
    return () => { alive.current = false; stop(); };
  }, [intervalMs, paused, poll]);
  const history = report?.history ?? []; const cpu = history.map(item => item.cpuUsagePercent.value).filter((value): value is number => value !== null); const memory = history.map(item => item.memoryUsagePercent.value).filter((value): value is number => value !== null); const network = report?.sample; const unavailable: Metric<number> = { value: null, status: "unavailable", reason: null };
  const historyDetail = language === "vi" ? "60 giây · chỉ mẫu thực" : "60 seconds · real samples only";
  return <section className="resource-page"><div className="panel resource-controls"><strong>{paused ? (language === "vi" ? "Đã tạm dừng" : "Paused") : `${language === "vi" ? "Đang lấy mẫu" : "Sampling"} · ${intervalMs / 1000}s`}</strong><div><button type="button" onClick={() => onPause(!paused)}>{paused ? (language === "vi" ? "Tiếp tục" : "Resume") : (language === "vi" ? "Tạm dừng" : "Pause")}</button><label>{language === "vi" ? "Khoảng lấy mẫu" : "Interval"}<select value={intervalMs} onChange={event => setIntervalMs(Number(event.target.value))}><option value={1000}>1s</option><option value={5000}>5s</option><option value={10000}>10s</option></select></label><button type="button" onClick={() => void poll()} disabled={polling}>{polling ? labels.loading : labels.refresh}</button></div></div>{error && <div className="notice error" role="alert">{language === "vi" ? "Không thể đọc mẫu tài nguyên." : "Unable to read resource sample."}</div>}<div className="resource-current"><ResourceValue label={labels.cpu} value={metric(network?.cpuUsagePercent ?? unavailable, labels.unavailable, value => `${value.toFixed(1)}%`)} /><ResourceValue label={labels.memory} value={metric(network?.memoryUsagePercent ?? unavailable, labels.unavailable, value => `${value.toFixed(1)}%`)} /><ResourceValue label={labels.network} value={network ? `${metric(network.networkReceiveBytesPerSecond, labels.unavailable, value => `${(value / 1024).toFixed(1)} KB/s`)} ↓ · ${metric(network.networkTransmitBytesPerSecond, labels.unavailable, value => `${(value / 1024).toFixed(1)} KB/s`)} ↑` : labels.unavailable} /></div><ResourceHistoryChart label={labels.cpu} samples={cpu} emptyLabel={labels.loading} detailLabel={historyDetail} /><ResourceHistoryChart label={labels.memory} samples={memory} emptyLabel={labels.loading} detailLabel={historyDetail} /><section className="panel"><h2>{labels.gpu}</h2><p>{metric(network?.gpuUsagePercent ?? unavailable, labels.unavailable, value => `${value.toFixed(1)}%`)}</p><small>{report ? `${language === "vi" ? "Cập nhật" : "Updated"}: ${new Date(Number(report.collectedAtMs)).toLocaleString(language)}` : labels.loading}</small></section></section>;
}

function ResourceValue({ label, value }: { label: string; value: string }) { return <section className="panel"><small>{label}</small><strong>{value}</strong></section>; }
