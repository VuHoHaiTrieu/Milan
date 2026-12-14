import { useCallback, useEffect, useRef, useState } from "react";
import { getBatteryReport, type BatteryReport, type MetricStatus } from "../../app/device";
import { presentBatteryValue, presentCapabilityName, presentCapabilityStatus } from "../../app/presentation";
import { AtlasIcon, Badge, Button } from "../../components/atlas";
import { TimedChart } from "../../components/visualization";
import { formatTimestamp } from "../../app/format";
import { startResourcePolling } from "../resources/resourcePolling";

type Language = "vi" | "en";
const text = {
  vi: { status: "Trạng thái pin", present: "Có pin", level: "Mức pin", charging: "Trạng thái sạc", source: "Nguồn điện", health: "Tình trạng pin", counter: "Bộ đếm sạc", temperature: "Nhiệt độ", voltage: "Điện áp", history: "Lịch sử quan sát", updated: "Cập nhật", unavailable: "Chưa khả dụng", absent: "Thiết bị không báo pin", loading: "Đang đọc dữ liệu pin…", error: "Không thể đọc dữ liệu pin", refresh: "Làm mới", capabilities: "Khả năng nền tảng", recommendations: "Khuyến nghị", noRecommendations: "Chưa có khuyến nghị dựa trên dữ liệu hiện tại." },
  en: { status: "Battery status", present: "Battery present", level: "Level", charging: "Charging state", source: "Power source", health: "Battery health", counter: "Charge counter", temperature: "Temperature", voltage: "Voltage", history: "Observed history", updated: "Updated", unavailable: "Unavailable", absent: "Device did not report a battery", loading: "Reading battery data…", error: "Unable to read battery data", refresh: "Refresh", capabilities: "Platform capability", recommendations: "Recommendations", noRecommendations: "No recommendations based on current evidence." },
} as const;

export function batteryMetricText<T>(metric: { value: T | null; status: MetricStatus }, fallback: string, render?: (value: T) => string) {
  return metric.status === "available" && metric.value !== null ? (render ? render(metric.value) : String(metric.value)) : fallback;
}

export function batteryHistoryBarHeight(metric: { value: number | null; status: MetricStatus }): number | null {
  if (metric.status !== "available" || metric.value === null || !Number.isFinite(metric.value)) return null;
  return Math.max(0, Math.min(100, metric.value));
}

function value<T>(metric: { value: T | null; status: MetricStatus }, fallback: string, render?: (value: T) => string) {
  return batteryMetricText(metric, fallback, render);
}

export default function BatteryCenter({ language }: { language: Language }) {
  const t = text[language];
  const [report, setReport] = useState<BatteryReport | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(false);
  const alive = useRef(true);
  const inFlight = useRef(false);
  const refresh = useCallback(async () => {
    if (inFlight.current || !alive.current) return;
    inFlight.current = true;
    setLoading(true); setError(false);
    try {
      const next = await getBatteryReport();
      if (alive.current) setReport(next);
    } catch {
      if (alive.current) setError(true);
    } finally {
      inFlight.current = false;
      if (alive.current) setLoading(false);
    }
  }, []);
  useEffect(() => {
    alive.current = true;
    const stop = startResourcePolling(refresh, 15000, false);
    return () => { alive.current = false; stop(); };
  }, [refresh]);
  if (loading && !report) return <div className="notice" role="status">{t.loading}</div>;
  if (error && !report) return <div className="notice error" role="alert">{t.error}<button type="button" onClick={() => void refresh()}>{t.refresh}</button></div>;
  if (!report) return null;
  const battery = report.battery;
  const absent = battery.present.value === false;
  const level = batteryHistoryBarHeight(battery.levelPercent);
  const vi = language === "vi";
  const sensors = [
    { label: t.health, value: value(battery.healthStatus, t.unavailable, raw => presentBatteryValue(raw, language)) },
    { label: t.counter, value: value(battery.chargeCounterUah, t.unavailable, v => `${v} µAh`) },
    { label: t.temperature, value: value(battery.temperatureCelsius, t.unavailable, v => `${v.toFixed(1)} °C`) },
    { label: t.voltage, value: value(battery.voltageMillivolts, t.unavailable, v => `${v} mV`) },
  ];
  const known = sensors.filter(metric => metric.value !== t.unavailable);
  return <section className="battery-center" aria-labelledby="battery-center-title">
    {error && <div className="notice error" role="alert">{t.error}</div>}
    <div className="atlas-card battery-hero">
      <div><AtlasIcon name="battery"/><h2 id="battery-center-title">{t.status}</h2><strong className="battery-level">{absent ? t.absent : level === null ? t.unavailable : `${level.toFixed(0)}%`}</strong>
        {level !== null && <div className="battery-outline" aria-hidden="true"><div style={{ width: `${level}%` }}/></div>}
        <Badge>{value(battery.chargingStatus, t.unavailable, raw => presentBatteryValue(raw, language))}</Badge>
      </div>
      <div><dl className="battery-facts"><dt>{t.source}</dt><dd>{value(battery.chargingSource, t.unavailable, raw => presentBatteryValue(raw, language))}</dd>
        <dt>{t.updated}</dt><dd>{formatTimestamp(Number(report.collectedAtMs), language)}</dd></dl>
        <Button onClick={() => void refresh()} disabled={loading}>{t.refresh}</Button></div>
    </div>
    <div className="battery-detail-grid">
      <TimedChart title={t.history} language={language} series={[t.level]} maximum={100} empty={vi ? "Milan cần ít nhất hai thời điểm có dữ liệu để hiển thị lịch sử." : "At least two sample times are needed to show history."}
        samples={report.history.map(sample => ({ at: Number(sample.collectedAtMs), values: [batteryHistoryBarHeight(sample.levelPercent)] }))} />
      <section className="atlas-card"><h2>{t.recommendations}</h2>{report.recommendations.length ? <ul className="battery-recommendations">{report.recommendations.map(item => <li key={item}>{vi && item === "Battery level is low; connect AC power when practical." ? "Mức pin thấp. Kết nối bộ sạc khi có thể." : item}</li>)}</ul> : <p className="muted">{t.noRecommendations}</p>}
        {known.length > 0 && <dl className="battery-facts">{known.map(item => <div key={item.label}><dt>{item.label}</dt><dd>{item.value}</dd></div>)}</dl>}</section>
    </div>
    <details className="atlas-card battery-capabilities"><summary>{t.capabilities}</summary>
      <dl className="battery-facts">{sensors.filter(item => item.value === t.unavailable).map(item => <div key={item.label}><dt>{item.label}</dt><dd>{item.value}</dd></div>)}</dl>
      {report.capabilities.map(item => <div className="capability-row" key={item.id}><strong>{presentCapabilityName(item.id, language)}</strong><span>{presentCapabilityStatus(item.status, language)}</span></div>)}
    </details>
  </section>;
}
