import { useCallback, useEffect, useRef, useState } from "react";
import { getResourceReport, type Metric, type ResourceReport, type ResourceSample } from "../../app/device";
import { getOrCreateSharedRequest, withTimeout, type SharedRequestRef } from "../../app/asyncRequest";
import { formatBytes, formatTimestamp } from "../../app/format";
import { Badge, Button, MetricCard } from "../../components/atlas";
import { TimedChart } from "../../components/visualization";
import { startResourcePolling, shouldAcceptResourceResponse } from "./resourcePolling";

function render(item: Metric<number> | undefined, fallback: string, format: (value: number) => string) {
  return item?.status === "available" && item.value !== null ? format(item.value) : fallback;
}

export default function ResourceCenter({ language, paused, onPause }: {
  language: "vi" | "en"; paused: boolean; onPause: (value: boolean) => void;
}) {
  const vi = language === "vi";
  const [report, setReport] = useState<ResourceReport | null>(null);
  const [intervalMs, setIntervalMs] = useState(5000);
  const [error, setError] = useState(false);
  const [polling, setPolling] = useState(false);
  const inFlight = useRef(false);
  const sequence = useRef(0);
  const alive = useRef(true);
  const request: SharedRequestRef<ResourceReport> = useRef(null);
  const poll = useCallback(async () => {
    if (inFlight.current || !alive.current) return;
    inFlight.current = true;
    setPolling(true);
    const current = ++sequence.current;
    try {
      const next = await withTimeout(getOrCreateSharedRequest(request, getResourceReport), 8000, "resource_timeout");
      if (shouldAcceptResourceResponse(current, sequence.current, alive.current)) { setReport(next); setError(false); }
    } catch {
      if (shouldAcceptResourceResponse(current, sequence.current, alive.current)) setError(true);
    } finally {
      inFlight.current = false;
      if (alive.current) setPolling(false);
    }
  }, []);
  useEffect(() => {
    alive.current = true;
    const stop = startResourcePolling(poll, intervalMs, paused);
    return () => { alive.current = false; stop(); };
  }, [intervalMs, paused, poll]);
  const history = report?.history ?? [];
  const now = report?.sample;
  const rate = (value: number) => `${formatBytes(Math.round(value))}/s`;
  const percent = (value: number) => `${value.toLocaleString(language, { maximumFractionDigits: 1 })}%`;
  const values = (first: keyof Omit<ResourceSample, "collectedAtMs">, second: keyof Omit<ResourceSample, "collectedAtMs">, divisor = 1) => history.map(sample => ({
    at: Number(sample.collectedAtMs), values: [sample[first], sample[second]].map(item => item.status === "available" && item.value !== null ? item.value / divisor : null),
  }));
  const empty = vi ? "Chưa đủ dữ liệu để vẽ biểu đồ." : "Waiting for more samples.";
  return <section className="resource-page">
    <div className="atlas-card resource-controls">
      <div><Badge state={paused ? "neutral" : "good"}>{paused ? (vi ? "Đã tạm dừng" : "Paused") : (vi ? "Đang theo dõi" : "Monitoring")}</Badge>
        {report && <small>{formatTimestamp(Number(report.collectedAtMs), language)}</small>}</div>
      <div><label>{vi ? "Lấy mẫu mỗi" : "Sample every"}<select value={intervalMs} onChange={event => setIntervalMs(Number(event.target.value))}><option value={1000}>1 s</option><option value={5000}>5 s</option><option value={10000}>10 s</option></select></label>
        <Button onClick={() => onPause(!paused)}>{paused ? (vi ? "Tiếp tục" : "Resume") : (vi ? "Tạm dừng" : "Pause")}</Button>
        <Button onClick={() => void poll()} disabled={polling}>{polling ? (vi ? "Đang đọc…" : "Reading…") : (vi ? "Làm mới" : "Refresh")}</Button></div>
    </div>
    {error && <div className="notice error" role="alert">{vi ? "Không thể đọc mẫu tài nguyên." : "Unable to read a resource sample."}</div>}
    <div className="resource-tiles">
      <MetricCard label="CPU" value={render(now?.cpuUsagePercent, "—", percent)} percent={now?.cpuUsagePercent.value} />
      <MetricCard label="RAM" value={render(now?.memoryUsagePercent, "—", percent)} percent={now?.memoryUsagePercent.value} />
      <MetricCard label="GPU" value={render(now?.gpuUsagePercent, vi ? "Chưa khả dụng" : "Unavailable", percent)} percent={now?.gpuUsagePercent.value} />
      <MetricCard label={vi ? "Ổ đĩa" : "Disk"} value={render(now?.diskReadBytesPerSecond, "—", rate)} detail={`↓ ${vi ? "Đọc" : "Read"} · ↑ ${render(now?.diskWriteBytesPerSecond, "—", rate)}`} />
      <MetricCard label={vi ? "Mạng" : "Network"} value={render(now?.networkReceiveBytesPerSecond, "—", rate)} detail={`↓ ${vi ? "Nhận" : "Receive"} · ↑ ${render(now?.networkTransmitBytesPerSecond, "—", rate)}`} />
    </div>
    <div className="resource-charts">
      <TimedChart title={vi ? "CPU và bộ nhớ" : "CPU and memory"} samples={values("cpuUsagePercent", "memoryUsagePercent")} series={["CPU", "RAM"]} empty={empty} language={language} maximum={100} />
      <TimedChart title={vi ? "Lưu lượng mạng" : "Network traffic"} samples={values("networkReceiveBytesPerSecond", "networkTransmitBytesPerSecond", 1024)} series={vi ? ["Nhận", "Gửi"] : ["Receive", "Send"]} empty={empty} language={language} unit="KiB/s" />
    </div>
  </section>;
}
