import { useCallback, useEffect, useRef, useState } from "react";
import "./App.css";
import mark from "./assets/atlas-core.svg";
import { clearStorageSnapshotHistory, createCleanupPreview, discoverCleanupCandidates, getCleanupAuditEvents, getCleanupRuleCatalog, getSystemSnapshot, getSystemSnapshotWithTimeout, validateCleanupApproval, type CandidateDiscovery, type CleanupCandidate, type CleanupPreview, type CleanupRule, type DeviceSnapshot, type Metric, type ScanJob } from "./app/device";
import StorageAnalyzer from "./features/disk-analyzer/StorageAnalyzer";
import ApplicationCenter from "./features/applications/ApplicationCenter";
import BatteryCenter from "./features/battery/BatteryCenter";
import ResourceCenter from "./features/resources/ResourceCenter";
import ProcessExplorer from "./features/processes/ProcessExplorer";
import AssistantView from "./features/assistant/AssistantView";
import AutomationView from "./features/automation/AutomationView";
import StartupCheck from "./features/automation/StartupCheck";
import ActivityView from "./features/activity/ActivityView";
import { recordActivity, type ActivityAction, type ActivityEntry, type ActivityOutcome } from "./app/activity";
import OverviewHealthPanel from "./features/overview/OverviewHealthPanel";
import SettingsView from "./features/settings/SettingsView";
import { calculateUsagePercent, formatBytes, formatTimestamp, isNearlyFull } from "./app/format";
import { RadialGauge, StorageDonut } from "./components/visualization";
import { presentPolicyValue } from "./app/presentation";
import { loadPreferences, savePreferences } from "./app/preferences";
import { getOrCreateSharedRequest, type SharedRequestRef } from "./app/asyncRequest";
import { startResourcePolling } from "./features/resources/resourcePolling";
import type { DiagnosticReport, LocalChange } from "./app/device";

type Language = "vi" | "en";
export type View = "assistant" | "overview" | "resources" | "storage" | "applications" | "battery" | "optimization" | "automation" | "activity" | "settings";
export const shouldPollOverview = (view: View): boolean => view === "overview";
export function shouldAcceptOverviewResponse(requestSequence: number, latestSequence: number, alive: boolean): boolean {
  return alive && requestSequence === latestSequence;
}
export function selectedCandidateSummary(candidates: CleanupCandidate[]): { knownBytes: number; unknownCount: number } {
  return candidates.reduce((summary, candidate) => {
    const size = candidate.logicalSizeBytes;
    if (size === null || !Number.isFinite(size) || size < 0) summary.unknownCount += 1;
    else summary.knownBytes += size;
    return summary;
  }, { knownBytes: 0, unknownCount: 0 });
}
const copy = {
  vi: { overview: "Tổng quan", resources: "Tài nguyên", storage: "Lưu trữ", optimization: "Tối ưu hóa", title: "Tổng quan thiết bị", atlas: "DEVICE ATLAS / 01", current: "THIẾT BỊ HIỆN TẠI", hardware: "Thông tin phần cứng", warning: "Lưu trữ gần đầy", warningHint: "Kiểm tra dung lượng còn trống", cpu: "CPU", memory: "RAM", disks: "Lưu trữ", explore: "Khám phá lưu trữ", refresh: "Làm mới", loading: "Đang đọc thông tin thiết bị…", error: "Không thể đọc thông tin thiết bị", stale: "Dữ liệu cũ", live: "Dữ liệu hiện tại", unavailable: "Không khả dụng", metricError: "Không thể đọc chỉ số này", os: "Hệ điều hành", total: "Tổng", available: "Còn trống", free: "trống", used: "Đã dùng", nearlyFull: "Ổ đĩa gần đầy", normal: "Bình thường", local: "Dữ liệu chỉ được xử lý cục bộ trên thiết bị.", gpu: "Đồ họa", battery: "Pin", manufacturer: "Nhà sản xuất", model: "Model", api: "Android API", abi: "ABI hỗ trợ", gpuUnavailable: "Chưa có dữ liệu đồ họa", batteryUnavailable: "Chưa có dữ liệu pin", health: "Sức khỏe thiết bị", coverage: "Độ phủ dữ liệu", capabilities: "Khả năng nền tảng", noFindings: "Chưa phát hiện cảnh báo", network: "Mạng", processes: "Tiến trình", unavailableData: "Dữ liệu chưa khả dụng", changeLanguage: "Đổi ngôn ngữ", changeTheme: "Đổi giao diện" },
  en: { overview: "Overview", resources: "Resources", storage: "Storage", optimization: "Optimization", title: "Device overview", atlas: "DEVICE ATLAS / 01", current: "CURRENT DEVICE", hardware: "Hardware details", warning: "Storage nearly full", warningHint: "Check available space", cpu: "CPU", memory: "RAM", disks: "Storage", explore: "Explore storage", refresh: "Refresh", loading: "Reading device information…", error: "Unable to read device information", stale: "Stale data", live: "Current data", unavailable: "Unavailable", metricError: "This metric could not be read", os: "Operating system", total: "Total", available: "Available", free: "free", used: "Used", nearlyFull: "Drive nearly full", normal: "Normal", local: "Data is processed locally on this device.", gpu: "Graphics", battery: "Battery", manufacturer: "Manufacturer", model: "Model", api: "Android API", abi: "Supported ABI", gpuUnavailable: "Graphics data unavailable", batteryUnavailable: "Battery data unavailable", health: "Device health", coverage: "Data coverage", capabilities: "Platform capabilities", noFindings: "No warnings detected", network: "Network", processes: "Processes", unavailableData: "Data unavailable", changeLanguage: "Change language", changeTheme: "Change theme" },
} as const;
type Texts = { [K in keyof typeof copy.vi]: string };

function App() {
  const [preferences, setPreferences] = useState(() => loadPreferences());
  const [monitoringPaused, setMonitoringPaused] = useState(false);
  const [activity, setActivity] = useState<ActivityEntry[]>([]);
  const onActivity = useCallback((action: ActivityAction, outcome: ActivityOutcome) => {
    const entry = { action, outcome, at: Date.now() };
    setActivity(current => recordActivity(current, entry));
  }, []);
  const preferencesRef = useRef(preferences);
  const language = preferences.language;
  const theme = preferences.theme;
  const [view, setView] = useState<View>("overview");
  const [showReport, setShowReport] = useState(false);
  const [startupReport, setStartupReport] = useState<DiagnosticReport | null>(null);
  const [startupReminderDismissed, dismissStartupReminder] = useState(false);
  const [snapshot, setSnapshot] = useState<DeviceSnapshot | null>(null);
  const [lastScan, setLastScan] = useState<ScanJob | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(false);
  const overviewInFlight = useRef(false);
  const overviewNativeRequest: SharedRequestRef<DeviceSnapshot> = useRef(null);
  const overviewSequence = useRef(0);
  const overviewAlive = useRef(true);
  const t: Texts = copy[language];
  const android = /Android/i.test(navigator.userAgent);
  const refresh = useCallback(async () => {
    if (overviewInFlight.current || !overviewAlive.current) return;
    overviewInFlight.current = true;
    const requestSequence = ++overviewSequence.current;
    setLoading(true);
    setError(false);
    try {
      const nativeRequest = getOrCreateSharedRequest(overviewNativeRequest, getSystemSnapshot);
      const next = await getSystemSnapshotWithTimeout(undefined, nativeRequest);
      if (shouldAcceptOverviewResponse(requestSequence, overviewSequence.current, overviewAlive.current)) setSnapshot(next);
    } catch {
      if (shouldAcceptOverviewResponse(requestSequence, overviewSequence.current, overviewAlive.current)) setError(true);
    } finally {
      overviewInFlight.current = false;
      if (overviewAlive.current) setLoading(false);
    }
  }, []);
  const clearHistory = useCallback(async () => { try { await clearStorageSnapshotHistory(); return true; } catch { return false; } }, []);
  useEffect(() => {
    preferencesRef.current = preferences;
    savePreferences(preferences);
  }, [preferences]);
  const applyLocalChange = (change: LocalChange): boolean => {
    if (change === "pauseMonitoring" || change === "resumeMonitoring") {
      setMonitoringPaused(change === "pauseMonitoring");
      return true;
    }
    const next = { ...preferencesRef.current };
    switch (change) {
      case "themeDark": next.theme = "dark"; break;
      case "themeLight": next.theme = "light"; break;
      case "themeSystem": next.theme = "system"; break;
      case "languageVi": next.language = "vi"; break;
      case "languageEn": next.language = "en"; break;
      default: return false;
    }
    if (!savePreferences(next)) return false;
    preferencesRef.current = next;
    setPreferences(next);
    return true;
  };
  useEffect(() => {
    overviewAlive.current = true;
    return () => { overviewAlive.current = false; };
  }, []);
  useEffect(() => {
    if (!shouldPollOverview(view)) return;
    // Paused monitoring preserves a one-time snapshot when entering Overview.
    if (monitoringPaused) return;
    return startResourcePolling(refresh, 5000, false);
  }, [monitoringPaused, refresh, view]);
  useEffect(() => {
    if (view === "overview" && monitoringPaused && !snapshot && !error) void refresh();
  }, [error, monitoringPaused, refresh, snapshot, view]);
  const navigation = [
    { id: "overview", icon: "overview", label: t.overview },
    { id: "assistant", icon: "assistant", label: language === "vi" ? "Trợ lý" : "Assistant" },
    { id: "resources", icon: "resources", label: t.resources },
    { id: "storage", icon: "storage", label: t.storage },
    { id: "applications", icon: "overview", label: language === "vi" ? "Ứng dụng" : "Apps" },
    { id: "battery", icon: "resources", label: t.battery },
    { id: "optimization", icon: "optimization", label: t.optimization },
    { id: "automation", icon: "resources", label: language === "vi" ? "Tự động" : "Automation" },
    { id: "activity", icon: "overview", label: language === "vi" ? "Hoạt động" : "Activity" },
    { id: "settings", icon: "optimization", label: language === "vi" ? "Cài đặt" : "Settings" },
  ] as const;
  const navigate = (next: View, actionId?: string) => {
    setStartupReport(null);
    setShowReport(actionId === "diagnostic.report.read" || actionId === "automation.evaluate");
    setView(next);
    window.scrollTo(0, 0);
  };
  const navLabel = language === "vi" ? "Điều hướng Milan" : "Milan navigation";
  const navButtons = (mobile: boolean) => navigation.map(({ id, icon, label }) =>
    <button key={id} type="button" className={`${mobile ? "" : "nav-item"} ${view === id ? "active" : ""}`.trim()}
      aria-current={view === id ? "page" : undefined} onClick={() => navigate(id)}>
      <Icon name={icon} /><span>{label}</span>
    </button>
  );
  const stale = snapshot !== null && Date.now() - snapshot.collectedAtMs > 15000;
  return <main className="app-shell" data-theme={theme} data-monitoring={monitoringPaused ? "paused" : "running"}>
    <header className="topbar"><button className="brand" type="button" onClick={() => setView("overview")} aria-label={t.overview}><img src={mark} alt="" /><strong>milan.</strong></button><div className="topbar-actions"><button type="button" onClick={() => setPreferences(current => ({ ...current, language: language === "vi" ? "en" : "vi" }))} aria-label={t.changeLanguage}>{language === "vi" ? "VI" : "EN"}</button><button type="button" onClick={() => setPreferences(current => ({ ...current, theme: theme === "system" ? "dark" : theme === "dark" ? "light" : "system" }))} aria-label={t.changeTheme}>{theme === "system" ? "◐" : theme === "dark" ? "☾" : "☀"}</button></div></header>
    <aside className="sidebar"><nav aria-label={navLabel}>{navButtons(false)}</nav></aside>
    <section className="content">
      <AssistantView active={view === "assistant"} language={language} onNavigate={navigate} onApply={applyLocalChange} onActivity={onActivity} />
      <AutomationView active={view === "automation"} monitoringPaused={monitoringPaused} language={language} onActivity={onActivity}
        onStartupDraftChange={() => dismissStartupReminder(true)} />
      {!startupReminderDismissed && <StartupCheck active={view === "overview"} language={language} onActivity={onActivity} onReport={report => {
        setStartupReport(report);
        setShowReport(true);
      }} />}
      {view === "assistant" || view === "automation" ? null : view === "activity" ? <ActivityView entries={activity} language={language} onClear={() => setActivity([])} /> : view === "overview" ? <><PageHeading eyebrow={t.atlas} title={t.title} /><button className="ask-milan" type="button" onClick={() => navigate("assistant")}>{language === "vi" ? "Hỏi Milan" : "Ask Milan"} <span aria-hidden="true">↗</span></button><>{loading && !snapshot && <div className="notice" role="status">{t.loading}</div>}{error && <div className="notice error" role="alert">{t.error}<button type="button" onClick={() => void refresh()}>{t.refresh}</button></div>}{snapshot && <><div className="snapshot-meta"><span className={stale ? "status-badge stale" : "status-badge"}><i />{stale ? t.stale : t.live}</span><span>{formatTimestamp(snapshot.collectedAtMs, language)}</span><button type="button" onClick={() => void refresh()} disabled={loading}>{t.refresh}</button></div><DeviceIdentity snapshot={snapshot} t={t} android={android} /><Attention snapshot={snapshot} t={t} /><ResourceOverview snapshot={snapshot} t={t} onExplore={() => setView("storage")} /><OverviewHealthPanel language={language} labels={t} onNavigate={navigate} showReport={showReport} suppliedReport={showReport ? startupReport : null} /></>}</></> : view === "resources" ? <><PageHeading eyebrow="DEVICE ATLAS / 02" title={t.resources} /><ResourceView language={language} paused={monitoringPaused} onPause={setMonitoringPaused} /></> : view === "applications" ? <><PageHeading eyebrow="DEVICE ATLAS / 04" title={language === "vi" ? "Ứng dụng" : "Applications"} /><ApplicationCenter language={language} /></> : view === "battery" ? <><PageHeading eyebrow="DEVICE ATLAS / 05" title={language === "vi" ? "Pin" : "Battery"} /><BatteryCenter language={language} /></> : view === "storage" ? <><PageHeading eyebrow="DEVICE ATLAS / 03" title={language === "vi" ? "Không gian lưu trữ" : "Storage space"} /><StorageAnalyzer language={language} initialJob={lastScan} onJobChange={setLastScan} /></> : view === "optimization" ? <><PageHeading eyebrow="DEVICE ATLAS / 06" title={t.optimization} /><OptimizationView language={language} jobId={lastScan?.result ? lastScan.jobId : null} /></> : <><PageHeading eyebrow="DEVICE ATLAS / 07" title={language === "vi" ? "Cài đặt" : "Settings"} /><SettingsView preferences={preferences} onChange={setPreferences} onClearHistory={clearHistory} /></>}
      <footer className="content-footer">MILAN / YOUR DEVICE. YOUR CONTROL.</footer>
    </section>
    <nav className="mobile-nav" aria-label={navLabel}>{navButtons(true)}</nav>
  </main>;
}

function PageHeading({ eyebrow, title }: { eyebrow: string; title: string }) { return <header className="page-heading"><p>{eyebrow}</p><h1>{title}</h1></header>; }
function Icon({ name }: { name: "overview" | "resources" | "storage" | "optimization" | "assistant" }) {
  if (name === "assistant") return <svg aria-hidden="true" viewBox="0 0 24 24"><path d="M4 5h16v11H10l-5 4v-4H4zM8 10h8M8 13h5" /></svg>;
  return name === "overview" ? <svg aria-hidden="true" viewBox="0 0 24 24"><path d="M6 4h12v16H6zM9 8h6M9 12h6M9 16h3" /></svg> : name === "resources" ? <svg aria-hidden="true" viewBox="0 0 24 24"><path d="M4 18V6M4 18h16M7 15l3-4 3 2 5-7" /></svg> : name === "storage" ? <svg aria-hidden="true" viewBox="0 0 24 24"><path d="M4 7h16v10H4zM7 4h10M7 20h10M8 10h8M8 14h5" /></svg> : <svg aria-hidden="true" viewBox="0 0 24 24"><path d="m12 3 2.2 5.1L20 10l-5.8 1.9L12 17l-2.2-5.1L4 10l5.8-1.9zM18 16v5M15.5 18.5h5" /></svg>; }
function OptimizationView({ language, jobId }: { language: Language; jobId: string | null }) {
  const [rules, setRules] = useState<CleanupRule[] | null>(null);
  const [discovery, setDiscovery] = useState<CandidateDiscovery | null>(null);
  const [audit, setAudit] = useState<Array<{ kind: string; outcome: string; reason: string; atMs: number }>>([]);
  const [preview, setPreview] = useState<CleanupPreview | null>(null);
  const [approval, setApproval] = useState<{ approved: boolean; reason: string; mutationEnabled: boolean } | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const alive = useRef(true);
  const actionInFlight = useRef(false);
  const rulesRequest: SharedRequestRef<CleanupRule[]> = useRef(null);
  const auditRequest: SharedRequestRef<Array<{ kind: string; outcome: string; reason: string; atMs: number }>> = useRef(null);
  const vi = language === "vi";
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  useEffect(() => {
    alive.current = true;
    let disposed = false;
    void getOrCreateSharedRequest(rulesRequest, getCleanupRuleCatalog).then(value => { if (!disposed && alive.current) setRules(value); }).catch(() => { if (!disposed && alive.current) setError("policy"); });
    void getOrCreateSharedRequest(auditRequest, getCleanupAuditEvents).then(value => { if (!disposed && alive.current) setAudit(value); }).catch(() => { if (!disposed && alive.current) setError("audit"); });
    return () => { disposed = true; };
  }, []);
  const discover = async () => {
    if (!jobId || actionInFlight.current || !alive.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null); setPreview(null); setApproval(null); setSelected(new Set());
    try { const next = await discoverCleanupCandidates(jobId); if (!alive.current) return; setDiscovery(next); setAudit(await getCleanupAuditEvents()); }
    catch { if (alive.current) setError("discovery"); } finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const candidates = (discovery?.candidates ?? []).filter(candidate => candidate.relativePath.toLowerCase().includes(query.toLowerCase()));
  const selectedCandidates = (discovery?.candidates ?? []).filter(candidate => selected.has(candidate.candidateId));
  const selectedSummary = selectedCandidateSummary(selectedCandidates);
  const toggle = (candidate: CleanupCandidate) => {
    setPreview(null); setApproval(null);
    setSelected(current => { const next = new Set(current); if (next.has(candidate.candidateId)) next.delete(candidate.candidateId); else next.add(candidate.candidateId); return next; });
  };
  const selectAll = () => { setPreview(null); setApproval(null); setSelected(new Set(candidates.map(candidate => candidate.candidateId))); };
  const makePreview = async () => {
    if (!jobId || !discovery || selectedCandidates.length === 0 || actionInFlight.current || !alive.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null);
    try {
      const next = await createCleanupPreview({ jobId, candidateIds: selectedCandidates.map(candidate => candidate.candidateId), sessionId: `session-${crypto.randomUUID()}` });
      if (!alive.current) return;
      setPreview(next); setAudit(await getCleanupAuditEvents());
    } catch { if (alive.current) setError("preview"); } finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const validate = async () => {
    if (!preview || actionInFlight.current || !alive.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null);
    try {
      const next = await validateCleanupApproval({ previewId: preview.previewId, scopeId: preview.scopeId, sessionId: preview.sessionId, candidateIds: preview.candidateIds, targetIdentities: preview.targetIdentities });
      if (!alive.current) return;
      setApproval(next); setAudit(await getCleanupAuditEvents());
    } catch { if (alive.current) setError("approval"); } finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  return <section className="panel optimization-view" aria-labelledby="optimization-title">
    <div className="panel-heading"><h2 id="optimization-title">{vi ? "Trung tâm phân tích an toàn" : "Safe optimization center"}</h2><span>RO</span></div>
    <p className="muted">{vi ? "Chỉ đọc metadata trong scope đã cấp quyền. Không có thao tác xóa, di chuyển, đổi tên hoặc ghi dữ liệu." : "Metadata-only within the granted scope. No delete, move, rename or write operation is available."}</p>
    <div className="optimization-controls"><span>{jobId ? (vi ? "Có kết quả Storage Analyzer" : "Storage scan result available") : (vi ? "Hãy chạy Storage Analyzer trước" : "Run Storage Analyzer first")}</span><button type="button" disabled={!jobId || busy} onClick={() => void discover()}>{busy ? (vi ? "Đang đọc…" : "Reading…") : (vi ? "Bắt đầu phân tích" : "Analyze optimization")}</button></div>
    {discovery && <>
      <div className="optimization-summary"><strong>{discovery.candidates.length}</strong> {vi ? "candidate đủ điều kiện" : "eligible candidates"} · <strong>{discovery.excludedCount}</strong> {vi ? "mục bị loại trừ" : "excluded"} · <strong>{discovery.unknownCount}</strong> {vi ? "mục chưa biết kích thước" : "unknown size"}</div>
      <div className="result-toolbar explorer-filters"><input value={query} onChange={event => setQuery(event.target.value)} placeholder={vi ? "Tìm candidate" : "Search candidates"} aria-label={vi ? "Tìm candidate" : "Search candidates"} /><button type="button" disabled={candidates.length === 0} onClick={selectAll}>{vi ? "Chọn tất cả trong scope" : "Select all in scope"}</button></div>
      {candidates.length === 0 ? <div className="notice">{vi ? "Không có mục được ủy quyền. Chính sách hiện mặc định từ chối vì chưa có nguồn gốc an toàn." : "No authorized candidates. Policy remains default-deny because safe provenance is not available."}</div> : <ul className="candidate-list">{candidates.map(candidate => <li key={candidate.candidateId}><label><input type="checkbox" checked={selected.has(candidate.candidateId)} onChange={() => toggle(candidate)} /><span><strong>{candidate.relativePath}</strong><small>{presentPolicyValue(candidate.reason, language)} · {presentPolicyValue(candidate.risk, language)} · {candidate.logicalSizeBytes === null ? (vi ? "không rõ kích thước" : "unknown size") : `${candidate.logicalSizeBytes} bytes`}</small></span></label></li>)}</ul>}
      {discovery.exclusions.length > 0 && <details><summary>{vi ? `Mục bị loại trừ (${discovery.exclusions.length})` : `Excluded entries (${discovery.exclusions.length})`}</summary><ul className="audit-list">{discovery.exclusions.slice(0, 20).map(item => <li key={item.relativePath}><strong>{item.relativePath}</strong><span>{presentPolicyValue(item.reason, language)}</span></li>)}</ul></details>}
      <div className="optimization-summary">{vi ? "Đã chọn" : "Selected"}: <strong>{selectedCandidates.length}</strong> · {vi ? "byte logic đã biết" : "known logical bytes"}: <strong>{selectedSummary.knownBytes}</strong>{selectedSummary.unknownCount > 0 && <span> · {selectedSummary.unknownCount} {vi ? "mục chưa biết kích thước" : "unknown-size items"}</span>}<button type="button" disabled={busy || selectedCandidates.length === 0} onClick={() => void makePreview()}>{vi ? "Tạo preview bất biến" : "Generate immutable preview"}</button></div>
    </>}
    {preview && <div className="preview-card"><h3>{vi ? "Preview bất biến" : "Immutable preview"}</h3><p>{preview.previewId} · {vi ? "hết hạn" : "expires"}: {new Date(Number(preview.expiresAtMs)).toLocaleString()}</p><p>Scope: {preview.scopeId} · Rule: {preview.ruleVersion}</p><p>{preview.mutationEnabled ? "Mutation enabled" : (vi ? "Chỉ xác minh read-only; chưa thực hiện dọn dẹp dữ liệu." : "Read-only validation only; no cleanup has been executed.")}</p><button type="button" disabled={busy} onClick={() => void validate()}>{vi ? "Xác minh approval read-only" : "Validate read-only approval"}</button></div>}
    {approval && <div className={approval.approved ? "notice" : "notice error"} role="status">{approval.approved ? (vi ? "Đã xác minh kế hoạch. Chưa thực hiện dọn dẹp dữ liệu." : "Plan verified. No data cleanup has been executed.") : `${vi ? "Approval bị từ chối" : "Approval denied"}: ${approval.reason}`}</div>}
    {!discovery && <div className="notice">{vi ? "Chạy phân tích để tạo báo cáo candidate thực tế. Không có dữ liệu mẫu." : "Run analysis to create a real candidate report. No sample data is used."}</div>}
    {error && <p role="alert">{vi ? `Không thể hoàn tất bước: ${error}.` : `Unable to complete step: ${error}.`}</p>}
    <h3>{vi ? "Danh mục chính sách" : "Policy catalog"}</h3>{rules?.map(rule => <div className="rule-row" key={rule.stableId}><strong>{presentPolicyValue(rule.stableId, language)}</strong><span>{rule.enabled ? (vi ? "Đã bật" : "Enabled") : (vi ? "Mặc định từ chối" : "Default deny")}</span><small>{rule.provenance}</small></div>)}
    <h3>{vi ? "Nhật ký audit" : "Audit journal"}</h3>{audit.length === 0 ? <p className="muted">{vi ? "Chưa có sự kiện." : "No events yet."}</p> : <ul className="audit-list">{audit.slice(-10).map((event, index) => <li key={`${event.atMs}-${index}`}><strong>{event.kind}</strong><span>{event.outcome} · {event.reason}</span></li>)}</ul>}
  </section>;
}
function metricText<T>(metric: Metric<T>, t: { unavailable: string; metricError: string }, render: (value: T) => string = String): string { return metric.status === "available" && metric.value !== null ? render(metric.value) : metric.status === "error" ? t.metricError : t.unavailable; }
function DeviceIdentity({ snapshot, t, android }: { snapshot: DeviceSnapshot; t: Texts; android: boolean }) { const title = metricText(snapshot.operatingSystem.name, t); const model = metricText(snapshot.device.model, t); return <section className="identity-panel" aria-labelledby="identity-title"><div><p className="section-kicker">{t.current}</p><h2 id="identity-title">{title}</h2><p className="identity-detail">{metricText(snapshot.cpu.brand, t)}</p><p className="identity-link">{t.hardware} <span aria-hidden="true">↗</span></p><div className="identity-meta"><span>{t.os}: {metricText(snapshot.operatingSystem.version, t)}</span>{model !== t.unavailable && <span>{t.model}: {model}</span>}{android && <span>{t.api}: {metricText(snapshot.device.androidApiLevel, t)}</span>}</div></div><DeviceIllustration android={android} /></section>; }
function DeviceIllustration({ android }: { android: boolean }) { return <svg className="device-illustration" viewBox="0 0 220 150" aria-label={android ? "Android device illustration" : "Computer device illustration"} role="img"><circle cx="110" cy="72" r="62" /><circle cx="110" cy="72" r="48" strokeDasharray="3 6" /><rect x={android ? 90 : 58} y={android ? 25 : 37} width={android ? 40 : 104} height={android ? 94 : 62} rx={android ? 9 : 5} /><path d={android ? "M100 32h20M100 112h20" : "M58 99 42 113h136l-16-14M42 113v6h136v-6"} /><rect x="101" y="63" width="18" height="18" rx="2" /><path d="M105 67h10v10h-10z" /></svg>; }
function Attention({ snapshot, t }: { snapshot: DeviceSnapshot; t: Texts }) { const full = snapshot.storage.some((drive) => isNearlyFull(calculateUsagePercent(drive.totalBytes.value !== null && drive.availableBytes.value !== null ? drive.totalBytes.value - drive.availableBytes.value : null, drive.totalBytes.value))); return full ? <div className="attention" role="status"><strong>{t.warning}</strong><span>{t.warningHint}</span></div> : null; }
function ResourceOverview({ snapshot, t, onExplore }: { snapshot: DeviceSnapshot; t: Texts; onExplore: () => void }) { return <section className="overview-data"><div className="gauge-grid"><RadialGauge label={t.cpu} value={snapshot.cpu.usagePercent.value} detail={`${metricText(snapshot.cpu.brand, t)} · ${metricText(snapshot.cpu.logicalThreads, t)} threads`} /><RadialGauge label={t.memory} value={calculateUsagePercent(snapshot.memory.usedBytes.value, snapshot.memory.totalBytes.value)} detail={snapshot.memory.totalBytes.value === null ? t.unavailable : `${formatBytes(snapshot.memory.totalBytes.value)} total`} /></div><div className="diagnostic-strip"><div><strong>{t.gpu}</strong><span>{snapshot.gpu.adapters[0]?.name.value ?? t.gpuUnavailable}</span></div><div><strong>{t.battery}</strong><span>{snapshot.battery.levelPercent.value === null ? t.batteryUnavailable : `${snapshot.battery.levelPercent.value.toFixed(0)}% · ${snapshot.battery.chargingStatus.value ?? ""}`}</span></div></div><h2>{t.disks}</h2><div className="storage-grid">{snapshot.storage.length === 0 ? <p className="muted">{t.unavailable}</p> : snapshot.storage.map((drive) => { const used = calculateUsagePercent(drive.totalBytes.value !== null && drive.availableBytes.value !== null ? drive.totalBytes.value - drive.availableBytes.value : null, drive.totalBytes.value); const full = isNearlyFull(used); return <StorageDonut key={drive.mountPoint.value} label={`${metricText(drive.mountPoint, t)} · ${metricText(drive.name, t)}`} usedPercent={used} freeLabel={metricText(drive.availableBytes, t, formatBytes)} totalLabel={metricText(drive.totalBytes, t, formatBytes)} warning={full} statusLabel={full ? t.nearlyFull : t.normal} />; })}</div><button className="explore-button" type="button" onClick={onExplore}>{t.explore} <span aria-hidden="true">↗</span></button></section>; }

function ResourceView({ language, paused, onPause }: { language: Language; paused: boolean; onPause: (value: boolean) => void }) {
  return <><ResourceCenter language={language} paused={paused} onPause={onPause} /><PageHeading eyebrow="DEVICE ATLAS / 03" title={copy[language].processes} /><ProcessExplorer language={language} paused={paused} onPause={onPause} /></>;
}
export default App;
