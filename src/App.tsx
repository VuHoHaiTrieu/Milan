import { useCallback, useEffect, useState } from "react";
import type { ReactNode } from "react";
import "./App.css";
import { getSystemSnapshot, type DeviceSnapshot, type Metric } from "./app/device";
import StorageAnalyzer from "./features/disk-analyzer/StorageAnalyzer";
import { calculateUsagePercent, formatBytes, formatPercent, formatTimestamp, isNearlyFull } from "./app/format";
import { APP_NAME, CURRENT_PHASE } from "./app/metadata";

type Language = "vi" | "en";
const copy = {
  vi: { overview: "Tổng quan", storage: "Lưu trữ", resources: "Tài nguyên", history: "Lịch sử", settings: "Cài đặt", notImplemented: "Chưa triển khai", title: "Chẩn đoán thiết bị", subtitle: "Thông tin được đọc cục bộ từ thiết bị này.", refresh: "Làm mới", loading: "Đang đọc thông tin thiết bị…", error: "Không thể đọc thông tin thiết bị", stale: "Dữ liệu cũ", live: "Dữ liệu hiện tại", os: "Hệ điều hành", cpu: "Bộ xử lý", memory: "Bộ nhớ", gpu: "Đồ họa", disks: "Ổ đĩa", device: "Thiết bị", manufacturer: "Nhà sản xuất", model: "Model", androidVersion: "Phiên bản Android", apiLevel: "Android API", abi: "ABI hỗ trợ", battery: "Pin", level: "Mức pin", chargingStatus: "Trạng thái sạc", chargingSource: "Nguồn sạc", temperature: "Nhiệt độ", voltage: "Điện áp", unavailable: "Không khả dụng", cores: "nhân", threads: "luồng", used: "Đã dùng", available: "Còn trống", total: "Tổng", free: "trống", nearlyFull: "Ổ đĩa gần đầy", local: "Dữ liệu chỉ được xử lý cục bộ trên thiết bị.", dedicatedVideoMemory: "Bộ nhớ đồ họa chuyên dụng", gpuUsage: "Mức sử dụng GPU", software: "Bộ điều hợp phần mềm", noGpu: "Không phát hiện bộ điều hợp DXGI.", gpuReadError: "Không thể đọc thông tin GPU từ DXGI.", metricError: "Không thể đọc chỉ số này.", scanTitle: "Phân tích thư mục chỉ đọc", scanPath: "Đường dẫn thư mục đã chọn", scanStart: "Bắt đầu phân tích", scanCancel: "Hủy", scanRunning: "Đang phân tích", scanFiles: "Tệp đã đọc", scanBytes: "Dung lượng đã biết", scanPartial: "Kết quả một phần", scanError: "Không thể phân tích phạm vi này", scanHint: "Chỉ dùng thư mục bạn chủ động chọn; Milan không sửa hoặc xóa dữ liệu." },
  en: { overview: "Overview", storage: "Storage", resources: "Resources", history: "History", settings: "Settings", notImplemented: "Coming soon", title: "Device diagnostics", subtitle: "Information is read locally from this device.", refresh: "Refresh", loading: "Reading device information…", error: "Unable to read device information", stale: "Stale data", live: "Current data", os: "Operating system", cpu: "Processor", memory: "Memory", gpu: "Graphics", disks: "Drives", device: "Device", manufacturer: "Manufacturer", model: "Model", androidVersion: "Android version", apiLevel: "Android API", abi: "Supported ABI", battery: "Battery", level: "Battery level", chargingStatus: "Charging status", chargingSource: "Charging source", temperature: "Temperature", voltage: "Voltage", unavailable: "Unavailable", cores: "cores", threads: "threads", used: "Used", available: "Available", total: "Total", free: "free", nearlyFull: "Drive nearly full", local: "Data is processed locally on this device.", dedicatedVideoMemory: "Dedicated video memory", gpuUsage: "GPU usage", software: "Software adapter", noGpu: "No DXGI adapter was reported.", gpuReadError: "GPU information could not be read from DXGI.", metricError: "This metric could not be read.", scanTitle: "Read-only folder analyzer", scanPath: "Selected folder path", scanStart: "Start analysis", scanCancel: "Cancel", scanRunning: "Analyzing", scanFiles: "Files read", scanBytes: "Known bytes", scanPartial: "Partial result", scanError: "This scope could not be analyzed", scanHint: "Use only a folder you intentionally select; Milan never changes or deletes data." },
} as const;

function App() {
  const [language, setLanguage] = useState<Language>("vi");
  const [snapshot, setSnapshot] = useState<DeviceSnapshot | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const t = copy[language] as Texts;
  const refresh = useCallback(async () => {
    setLoading(true); setError(null);
    try { setSnapshot(await getSystemSnapshot()); } catch { setError(t.error); }
    finally { setLoading(false); }
  }, [t.error]);
  useEffect(() => { void refresh(); const timer = window.setInterval(() => void refresh(), 5000); return () => window.clearInterval(timer); }, [refresh]);
  const stale = snapshot !== null && Date.now() - snapshot.collectedAtMs > 15000;

  return <main className="app-shell">
    <aside className="sidebar" aria-label={t.overview}>
      <div className="brand"><span className="brand-mark" aria-hidden="true">M</span><div><strong>{APP_NAME}</strong><span>Local-first device care</span></div></div>
      <nav><a className="nav-item active" href="#overview" aria-current="page">{t.overview}</a><a className="nav-item" href="#storage">{t.storage}</a><span className="nav-item upcoming" aria-disabled="true">{t.resources} · {t.notImplemented}</span><span className="nav-item upcoming" aria-disabled="true">{t.history} · {t.notImplemented}</span><span className="nav-item upcoming" aria-disabled="true">{t.settings} · {t.notImplemented}</span></nav>
      <p className="privacy-note">{t.local}</p>
    </aside>
    <section className="content" id="overview" aria-labelledby="page-title">
      <header className="page-header"><div><p className="eyebrow">{CURRENT_PHASE.toUpperCase()} · DEVICE DIAGNOSTICS</p><h1 id="page-title">{t.title}</h1><p className="subtitle">{t.subtitle}</p></div><div className="header-actions"><button className="language-button" type="button" onClick={() => setLanguage(language === "vi" ? "en" : "vi")} aria-label="Change language">{language === "vi" ? "EN" : "VI"}</button><button className="refresh-button" type="button" onClick={() => void refresh()} disabled={loading}>{t.refresh}</button></div></header>
      {loading && !snapshot && <div className="notice" role="status">{t.loading}</div>}
      {error && <div className="notice error" role="alert"><strong>{t.error}</strong><span>{error}</span><button type="button" onClick={() => void refresh()}>{t.refresh}</button></div>}
      {snapshot && <>
        <div className="snapshot-meta" role="status"><span className={stale ? "status-badge stale" : "status-badge"}><span aria-hidden="true" /> {stale ? t.stale : t.live}</span><span>{formatTimestamp(snapshot.collectedAtMs, language)}</span></div>
        <section className="metric-grid" aria-label={t.overview}>
          <MetricCard icon="◉" title={t.os} value={metricText(snapshot.operatingSystem.name, t)} detail={`${metricText(snapshot.operatingSystem.version, t)} · ${metricText(snapshot.operatingSystem.architecture, t)}`} />
          <MetricCard icon="⌁" title={t.cpu} value={metricText(snapshot.cpu.usagePercent, t, formatPercent)} detail={`${metricText(snapshot.cpu.brand, t)} · ${metricText(snapshot.cpu.physicalCores, t)} ${t.cores} · ${metricText(snapshot.cpu.logicalThreads, t)} ${t.threads}`}><ProgressBar label={t.cpu} value={snapshot.cpu.usagePercent} /></MetricCard>
          <MetricCard icon="▣" title={t.memory} value={metricText(snapshot.memory.usedBytes, t, formatBytes)} detail={`${t.total}: ${metricText(snapshot.memory.totalBytes, t, formatBytes)} · ${t.available}: ${metricText(snapshot.memory.availableBytes, t, formatBytes)}`}><ProgressBar label={t.memory} value={percentage(snapshot.memory.usedBytes, snapshot.memory.totalBytes)} /></MetricCard>
          <GpuCard snapshot={snapshot} t={t} />
          <DeviceCard snapshot={snapshot} t={t} />
          <BatteryCard snapshot={snapshot} t={t} />
        </section>
        <StoragePanel snapshot={snapshot} t={t} />
      </>}
      <StorageAnalyzer language={language} />
      <footer className="content-footer">Milan · Mobile-first · No telemetry by default</footer>
    </section>
  </main>;
}

type Texts = typeof copy[Language];
function metricText<T>(metric: Metric<T>, t: Texts, render: (value: T) => string = String): string { return metric.status === "available" && metric.value !== null ? render(metric.value) : metric.status === "error" ? t.metricError : t.unavailable; }
function percentage(used: Metric<number>, total: Metric<number>): number | null { return calculateUsagePercent(used.value, total.value); }
function ProgressBar({ label, value }: { label: string; value: Metric<number> | number | null }) { const numeric = typeof value === "number" ? value : value?.value ?? null; const bounded = numeric === null ? null : Math.max(0, Math.min(100, numeric)); return <div className="progress-wrap"><div className="progress-track" role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={bounded ?? undefined}><span style={{ width: `${bounded ?? 0}%` }} /></div><span>{bounded === null ? "—" : formatPercent(bounded)}</span></div>; }
function MetricCard({ icon, title, value, detail, children }: { icon: string; title: string; value: string; detail: string; children?: ReactNode }) { return <article className="metric-card"><div className="metric-heading"><span className="metric-icon" aria-hidden="true">{icon}</span><p>{title}</p></div><strong>{value}</strong><span className="metric-detail">{detail}</span>{children}</article>; }
function InfoRow({ label, value }: { label: string; value: string }) { return <span className="info-row"><span>{label}</span><strong>{value}</strong></span>; }
function DeviceCard({ snapshot, t }: { snapshot: DeviceSnapshot; t: Texts }) { return <article className="metric-card info-card"><div className="metric-heading"><span className="metric-icon" aria-hidden="true">⌂</span><p>{t.device}</p></div><InfoRow label={t.manufacturer} value={metricText(snapshot.device.manufacturer, t)} /><InfoRow label={t.model} value={metricText(snapshot.device.model, t)} /><InfoRow label={t.androidVersion} value={`${metricText(snapshot.device.androidVersion, t)} · ${t.apiLevel}: ${metricText(snapshot.device.androidApiLevel, t)}`} /><InfoRow label={t.abi} value={metricText(snapshot.device.supportedAbis, t, (abis) => abis.join(", "))} /></article>; }
function BatteryCard({ snapshot, t }: { snapshot: DeviceSnapshot; t: Texts }) { return <article className="metric-card info-card"><div className="metric-heading"><span className="metric-icon" aria-hidden="true">♢</span><p>{t.battery}</p></div><strong>{metricText(snapshot.battery.levelPercent, t, formatPercent)}</strong><ProgressBar label={t.level} value={snapshot.battery.levelPercent} /><InfoRow label={t.chargingStatus} value={metricText(snapshot.battery.chargingStatus, t)} /><InfoRow label={t.chargingSource} value={metricText(snapshot.battery.chargingSource, t)} /><InfoRow label={t.temperature} value={metricText(snapshot.battery.temperatureCelsius, t, (value) => `${value.toFixed(1)} °C`)} /><InfoRow label={t.voltage} value={metricText(snapshot.battery.voltageMillivolts, t, (value) => `${value} mV`)} /></article>; }
function GpuCard({ snapshot, t }: { snapshot: DeviceSnapshot; t: Texts }) { return <article className="metric-card gpu-card"><div className="metric-heading"><span className="metric-icon" aria-hidden="true">△</span><p>{t.gpu}</p></div>{snapshot.gpu.adapters.length === 0 ? <strong>{snapshot.gpu.status === "error" ? t.gpuReadError : t.noGpu}</strong> : snapshot.gpu.adapters.map((adapter) => <div className="gpu-entry" key={`${adapter.name.value}-${adapter.software}`}><strong>{metricText(adapter.name, t)}</strong><span>{adapter.software ? t.software : `${t.dedicatedVideoMemory}: ${metricText(adapter.dedicatedMemoryBytes, t, formatBytes)}`}</span><span>{t.gpuUsage}: {metricText(adapter.usagePercent, t, formatPercent)}</span></div>)}</article>; }
function StoragePanel({ snapshot, t }: { snapshot: DeviceSnapshot; t: Texts }) { return <section className="panel" id="storage" aria-labelledby="storage-title"><div className="panel-heading"><h2 id="storage-title">{t.disks}</h2><span>{snapshot.storage.length}</span></div>{snapshot.storage.length === 0 ? <p className="muted">{t.unavailable}</p> : <div className="drive-list">{snapshot.storage.map((drive) => { const used = percentage({ ...drive.totalBytes, value: drive.totalBytes.value !== null && drive.availableBytes.value !== null ? drive.totalBytes.value - drive.availableBytes.value : null }, drive.totalBytes); const nearlyFull = isNearlyFull(used); return <article className={`drive${nearlyFull ? " nearly-full" : ""}`} key={drive.mountPoint.value}><div className="drive-main"><div className="drive-title"><span className="drive-icon" aria-hidden="true">▰</span><div><strong>{metricText(drive.mountPoint, t)}</strong><span>{metricText(drive.name, t)}</span></div></div><ProgressBar label={metricText(drive.mountPoint, t)} value={used} /></div><div className="drive-size"><strong>{metricText(drive.availableBytes, t, formatBytes)} {t.free}</strong><span>{t.used}: {used === null ? t.unavailable : formatPercent(used)} · {t.total}: {metricText(drive.totalBytes, t, formatBytes)}</span>{nearlyFull && <b role="status">⚠ {t.nearlyFull}</b>}</div></article>; })}</div>}</section>; }
export default App;
