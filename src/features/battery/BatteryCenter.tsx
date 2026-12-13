import { useCallback, useEffect, useRef, useState } from "react";
import { getBatteryReport, type BatteryReport, type MetricStatus } from "../../app/device";
import { presentBatteryValue, presentCapabilityName, presentCapabilityStatus } from "../../app/presentation";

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
  useEffect(() => { alive.current = true; void refresh(); return () => { alive.current = false; }; }, [refresh]);
  if (loading && !report) return <div className="notice" role="status">{t.loading}</div>;
  if (error && !report) return <div className="notice error" role="alert">{t.error}<button type="button" onClick={() => void refresh()}>{t.refresh}</button></div>;
  if (!report) return null;
  const battery = report.battery;
  const absent = battery.present.value === false;
  return <section className="battery-center" aria-labelledby="battery-center-title">
    <div className="panel battery-hero"><div><p className="section-kicker">{t.status}</p><h2 id="battery-center-title">{absent ? t.absent : value(battery.levelPercent, t.unavailable, v => `${v.toFixed(0)}%`)}</h2><p>{t.updated}: {new Date(Number(report.collectedAtMs)).toLocaleString(language)}</p></div><button type="button" onClick={() => void refresh()} disabled={loading}>{t.refresh}</button></div>
    <div className="battery-metric-grid">
      <MetricCard label={t.present} value={value(battery.present, t.unavailable, v => v ? (language === "vi" ? "Có" : "Yes") : (language === "vi" ? "Không" : "No"))} />
      <MetricCard label={t.charging} value={value(battery.chargingStatus, t.unavailable, raw => presentBatteryValue(raw, language))} />
      <MetricCard label={t.source} value={value(battery.chargingSource, t.unavailable, raw => presentBatteryValue(raw, language))} />
      <MetricCard label={t.health} value={value(battery.healthStatus, t.unavailable, raw => presentBatteryValue(raw, language))} />
      <MetricCard label={t.counter} value={value(battery.chargeCounterUah, t.unavailable, v => `${v} µAh`)} />
      <MetricCard label={t.temperature} value={value(battery.temperatureCelsius, t.unavailable, v => `${v.toFixed(1)} °C`)} />
      <MetricCard label={t.voltage} value={value(battery.voltageMillivolts, t.unavailable, v => `${v} mV`)} />
    </div>
    <section className="panel battery-history"><h3>{t.history}</h3>{report.history.length === 0 ? <p className="muted">{t.unavailable}</p> : <div className="battery-history-bars" aria-label={t.history}>{report.history.map((sample, index) => { const height = batteryHistoryBarHeight(sample.levelPercent); return <span className={height === null ? "unavailable" : undefined} key={`${sample.collectedAtMs}-${index}`} style={height === null ? undefined : { height: `${height}%` }} title={value(sample.levelPercent, t.unavailable, v => `${v.toFixed(0)}%`)} />; })}</div>}</section>
    <div className="battery-detail-grid"><section className="panel"><h3>{t.capabilities}</h3>{report.capabilities.map(item => <div className="capability-row" key={item.id}><strong>{presentCapabilityName(item.id, language)}</strong><span>{presentCapabilityStatus(item.status, language)}</span><small>{item.reason ?? item.evidence}</small></div>)}</section><section className="panel"><h3>{t.recommendations}</h3>{report.recommendations.length ? <ul className="audit-list">{report.recommendations.map(item => <li key={item}><span>{item}</span></li>)}</ul> : <p className="muted">{t.noRecommendations}</p>}</section></div>
  </section>;
}

function MetricCard({ label, value: rendered }: { label: string; value: string }) { return <div className="panel battery-metric"><small>{label}</small><strong>{rendered}</strong></div>; }
