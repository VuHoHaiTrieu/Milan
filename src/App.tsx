import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import "./atlas.css";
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
import { AtlasIcon, Badge, Button, Dialog, IconButton, MetricCard } from "./components/atlas";
import { TimedChart, type TimedSample } from "./components/visualization";
import VolumeList from "./components/VolumeList";
import { presentBatteryValue, presentFinding, presentPolicyValue, presentSeverity } from "./app/presentation";
import { loadPreferences, savePreferences } from "./app/preferences";
import { getOrCreateSharedRequest, type SharedRequestRef } from "./app/asyncRequest";
import { startResourcePolling } from "./features/resources/resourcePolling";
import { getAssistantModelStatus, getHealthAssessment, getResourceReport, type AssistantModelStatus, type DiagnosticReport, type FileSearchQuery, type HealthAssessment, type LocalChange, type ResourceReport } from "./app/device";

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
  const [fileSearch, setFileSearch] = useState<FileSearchQuery | null>(null);
  const [collapsed, setCollapsed] = useState(false);
  const [moreOpen, setMoreOpen] = useState(false);
  const [tip, setTip] = useState<{ label: string; x: number; y: number } | null>(null);
  const [useModel, setUseModel] = useState(false);
  const [modelStatus, setModelStatus] = useState<AssistantModelStatus | null>(null);
  const main = useRef<HTMLElement>(null);
  const positions = useRef<Partial<Record<View, number>>>({});
  const navigated = useRef(false);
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
  const vi = language === "vi";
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
  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);
  useEffect(() => {
    let disposed = false;
    const read = () => void getAssistantModelStatus().then(status => {
      if (!disposed) setModelStatus(status);
    }).catch(() => { if (!disposed) setModelStatus(null); });
    read();
    const timer = window.setInterval(read, 4000);
    return () => { disposed = true; window.clearInterval(timer); };
  }, []);
  const labels: Record<View, string> = {
    overview: t.overview, assistant: vi ? "Trợ lý" : "Assistant", resources: t.resources, storage: t.storage,
    applications: vi ? "Ứng dụng" : "Apps", battery: t.battery, optimization: t.optimization,
    automation: vi ? "Tự động" : "Automation", activity: vi ? "Hoạt động" : "Activity", settings: vi ? "Cài đặt" : "Settings",
  };
  const groups: Array<{ label: string; views: View[] }> = [
    { label: vi ? "Không gian làm việc" : "Workspace", views: ["overview", "assistant"] },
    { label: vi ? "Thiết bị" : "Device", views: ["resources", "storage", "applications", "battery"] },
    { label: vi ? "Quản lý" : "Management", views: ["optimization", "automation", "activity"] },
    { label: vi ? "Hệ thống" : "System", views: ["settings"] },
  ];
  const mobileViews: View[] = ["overview", "assistant", "resources", "storage"];
  const secondaryViews = groups.flatMap(group => group.views).filter(id => !mobileViews.includes(id));
  const navigate = (next: View, actionId?: string, search?: FileSearchQuery) => {
    positions.current[view] = main.current?.scrollTop ?? 0;
    navigated.current = next !== view;
    if (actionId) positions.current[next] = 0;
    setStartupReport(null);
    setShowReport(actionId === "diagnostic.report.read" || actionId === "automation.evaluate");
    setMoreOpen(false);
    setTip(null);
    setFileSearch(next === "storage" ? search ?? null : null);
    setView(next);
  };
  useLayoutEffect(() => {
    const content = main.current;
    if (!content) return;
    if (navigated.current) {
      const heading = Array.from(content.querySelectorAll<HTMLHeadingElement>("h1"))
        .find(element => !element.closest("[hidden]"));
      if (heading) {
        heading.tabIndex = -1;
        heading.focus({ preventScroll: true });
      } else {
        content.focus({ preventScroll: true });
      }
    }
    content.scrollTop = positions.current[view] ?? 0;
  }, [view]);
  const navLabel = vi ? "Điều hướng Milan" : "Milan navigation";
  const more = vi ? "Thêm" : "More";
  const showTip = (id: View, button: HTMLButtonElement) => {
    if (!collapsed || !button.closest(".sidebar")) return;
    const box = button.getBoundingClientRect();
    setTip({ label: labels[id], x: box.right + 8, y: box.top + box.height / 2 });
  };
  const navButton = (id: View) => <button key={id} type="button" className="nav-item"
    aria-label={labels[id]} aria-current={view === id ? "page" : undefined} onClick={() => navigate(id)}
    onMouseEnter={event => showTip(id, event.currentTarget)} onMouseLeave={() => setTip(null)}
    onFocus={event => showTip(id, event.currentTarget)} onBlur={() => setTip(null)}>
    <AtlasIcon name={id} /><span>{labels[id]}</span>
  </button>;
  const brand = (extraClass: string) => <button className={`brand ${extraClass}`} type="button" onClick={() => navigate("overview")} aria-label={`Milan · ${t.overview}`}><img src={mark} alt="" /><strong>milan.</strong></button>;
  const modelReady = modelStatus === "available" || modelStatus === "running";
  const stale = snapshot !== null && Date.now() - snapshot.collectedAtMs > 15000;
  return <div className="app-shell" data-theme={theme} data-sidebar={collapsed ? "collapsed" : "expanded"} data-monitoring={monitoringPaused ? "paused" : "running"}>
    <a href="#workspace" className="skip-link">{vi ? "Bỏ qua điều hướng" : "Skip navigation"}</a>
    <aside className="sidebar">
      <div className="sidebar-brand">{brand("desktop-brand")}</div>
      <nav aria-label={navLabel} onScroll={() => setTip(null)}>{groups.map(group => <div className="nav-group" key={group.label}><span className="nav-group-label">{group.label}</span>{group.views.map(navButton)}</div>)}</nav>
    </aside>
    {tip && collapsed && <span className="sidebar-tip" aria-hidden="true" style={{ left: tip.x, top: tip.y }}>{tip.label}</span>}
    <header className="topbar">
      {brand("mobile-brand")}
      <div className="topbar-location">
        <IconButton icon="sidebar" className="sidebar-toggle" aria-expanded={!collapsed} label={collapsed ? (vi ? "Mở rộng thanh bên" : "Expand sidebar") : (vi ? "Thu gọn thanh bên" : "Collapse sidebar")} onClick={() => { setTip(null); setCollapsed(value => !value); }} />
        <span>{vi ? "Thiết bị của tôi" : "My device"}</span>
      </div>
      <div className="topbar-actions">
        {modelReady && <span className="topbar-model"><Badge state="good">{modelStatus === "running" ? (vi ? "AI đang chạy" : "AI running") : (vi ? "AI khả dụng" : "AI available")}</Badge></span>}
        <Button tone="quiet" onClick={() => setPreferences(current => ({ ...current, language: vi ? "en" : "vi" }))} aria-label={t.changeLanguage}>{vi ? "VI" : "EN"}</Button>
        <IconButton icon="theme" label={`${t.changeTheme} · ${theme === "system" ? (vi ? "Theo hệ thống" : "System") : theme === "dark" ? (vi ? "Tối" : "Dark") : (vi ? "Sáng" : "Light")}`} onClick={() => setPreferences(current => ({ ...current, theme: theme === "system" ? "dark" : theme === "dark" ? "light" : "system" }))} />
      </div>
    </header>
    <main className="content" id="workspace" ref={main} tabIndex={-1} data-view={view} aria-label={labels[view]}>
      <AssistantView active={view === "assistant"} language={language} onNavigate={navigate} onApply={applyLocalChange} onActivity={onActivity}
        useModel={useModel} onUseModel={setUseModel} modelStatus={modelStatus} onModelStatus={setModelStatus} />
      <AutomationView active={view === "automation"} monitoringPaused={monitoringPaused} language={language} onActivity={onActivity}
        onStartupDraftChange={() => dismissStartupReminder(true)} onOpenActivity={() => navigate("activity")} />
      {!startupReminderDismissed && <StartupCheck active={view === "overview"} language={language} onActivity={onActivity} onReport={report => {
        setStartupReport(report);
        setShowReport(true);
      }} />}
      <div className="page-body" hidden={view === "assistant" || view === "automation"}>
        {view === "overview" && <>
          <PageHeading title={t.title} />
          {loading && !snapshot && <div className="notice atlas-skeleton" role="status">{t.loading}</div>}
          {error && <div className="notice error" role="alert">{t.error}<Button onClick={() => void refresh()}>{t.refresh}</Button></div>}
          {snapshot && <>
            <DeviceIdentity snapshot={snapshot} t={t} android={android} />
            <div className="snapshot-meta"><Badge state={stale ? "warning" : "good"}>{stale ? t.stale : t.live}</Badge><span>{formatTimestamp(snapshot.collectedAtMs, language)}</span><Button onClick={() => void refresh()} disabled={loading}>{t.refresh}</Button></div>
            <OverviewDashboard snapshot={snapshot} t={t} language={language} android={android} paused={monitoringPaused} onNavigate={navigate} />
            <OverviewHealthPanel language={language} labels={t} onNavigate={navigate} showReport={showReport} suppliedReport={showReport ? startupReport : null} />
          </>}
        </>}
        {view === "resources" && <><PageHeading title={t.resources} /><ResourceView language={language} paused={monitoringPaused} onPause={setMonitoringPaused} /></>}
        {view === "applications" && <><PageHeading title={vi ? "Ứng dụng" : "Applications"} /><ApplicationCenter language={language} /></>}
        {view === "battery" && <><PageHeading title={t.battery} /><BatteryCenter language={language} /></>}
        {view === "storage" && <><PageHeading title={vi ? "Không gian lưu trữ" : "Storage space"} /><StorageAnalyzer language={language} initialJob={fileSearch ? null : lastScan} onJobChange={setLastScan} volumes={snapshot?.storage ?? []} fileSearch={fileSearch} /></>}
        {view === "optimization" && <><PageHeading title={t.optimization} /><OptimizationView language={language} jobId={lastScan?.result ? lastScan.jobId : null} onStorage={() => navigate("storage")} /></>}
        {view === "activity" && <ActivityView entries={activity} language={language} onClear={() => setActivity([])} onAssistant={() => navigate("assistant")} />}
        {view === "settings" && <><PageHeading title={labels.settings} /><SettingsView preferences={preferences} onChange={setPreferences} onClearHistory={clearHistory} modelStatus={modelStatus} useModel={useModel} onAssistant={() => navigate("assistant")} /></>}
      </div>
    </main>
    <nav className="mobile-nav" aria-label={navLabel}>{mobileViews.map(navButton)}<button type="button" className="nav-item" aria-expanded={moreOpen} aria-current={secondaryViews.includes(view) ? "page" : undefined} onClick={() => setMoreOpen(true)}><AtlasIcon name="more"/><span>{more}</span></button></nav>
    {moreOpen && <Dialog drawer label={more} closeLabel={vi ? "Đóng" : "Close"} onClose={() => setMoreOpen(false)}><nav className="more-links" aria-label={more}>{secondaryViews.map(navButton)}</nav></Dialog>}
  </div>;
}

function PageHeading({ title }: { title: string }) { return <header className="page-heading"><h1>{title}</h1></header>; }
function OptimizationView({ language, jobId, onStorage }: { language: Language; jobId: string | null; onStorage: () => void }) {
  const [rules, setRules] = useState<CleanupRule[] | null>(null);
  const [discovery, setDiscovery] = useState<CandidateDiscovery | null>(null);
  const [audit, setAudit] = useState<Array<{ kind: string; outcome: string; reason: string; atMs: number }>>([]);
  const [preview, setPreview] = useState<CleanupPreview | null>(null);
  const [approval, setApproval] = useState<{ approved: boolean; reason: string; mutationEnabled: boolean } | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [deviceHealth, setDeviceHealth] = useState<HealthAssessment | null>(null);
  const [healthError, setHealthError] = useState(false);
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
  useEffect(() => {
    let disposed = false;
    void getHealthAssessment().then(value => { if (!disposed) setDeviceHealth(value); })
      .catch(() => { if (!disposed) setHealthError(true); });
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
  return <section className="optimization-view" aria-labelledby="optimization-title">
    <div className="optimization-layout">
      <section className="atlas-card"><h2 id="optimization-title">{vi ? "Phát hiện trên thiết bị" : "Device findings"}</h2>
        {healthError && <p className="notice error" role="alert">{vi ? "Chưa đọc được tình trạng thiết bị." : "Device findings could not be read."}</p>}
        {!deviceHealth && !healthError && <p className="muted" role="status">{vi ? "Đang kiểm tra thiết bị…" : "Checking device…"}</p>}
        {deviceHealth && (deviceHealth.findings.length > 0 ? <ul className="finding-list">{deviceHealth.findings.map(finding => {
          const item = presentFinding(finding, language);
          return <li key={finding.id}><Badge state="warning">{presentSeverity(finding.severity, language)}</Badge><strong>{item.title} · {item.evidence}</strong>{item.action && <p>{item.action}</p>}</li>;
        })}</ul> : <p className="muted">{vi ? "Chưa có cảnh báo từ các chỉ số đọc được." : "No warnings from the metrics that were read."}</p>)}
      </section>
      <section className="atlas-card"><h2>{vi ? "Xem xét dung lượng" : "Review storage"}</h2><p className="muted">{vi ? "Chọn và phân tích thư mục trong Lưu trữ. Milan chỉ xem xét các mục trong thư mục đã được cấp quyền." : "Select and scan a folder in Storage. Milan reviews only entries in the folder you grant access to."}</p>
        <Badge>{vi ? "Dọn dẹp chưa khả dụng" : "Cleanup unavailable"}</Badge>
        <div className="button-row optimization-buttons"><Button onClick={onStorage}>{vi ? "Mở Lưu trữ" : "Open Storage"}</Button><Button tone="primary" disabled={!jobId || busy} onClick={() => void discover()}>{busy ? (vi ? "Đang đọc…" : "Reading…") : (vi ? "Xem kết quả phân tích" : "Review scan results")}</Button></div>
      </section>
    </div>
    {discovery && <>
      <div className="optimization-summary"><strong>{discovery.candidates.length}</strong> {vi ? "mục đủ điều kiện" : "eligible entries"} · <strong>{discovery.excludedCount}</strong> {vi ? "mục bị loại trừ" : "excluded"} · <strong>{discovery.unknownCount}</strong> {vi ? "mục chưa biết kích thước" : "unknown size"}</div>
      <div className="result-toolbar explorer-filters"><input value={query} onChange={event => setQuery(event.target.value)} placeholder={vi ? "Tìm mục" : "Search entries"} aria-label={vi ? "Tìm mục" : "Search entries"} /><button type="button" disabled={candidates.length === 0} onClick={selectAll}>{vi ? "Chọn tất cả kết quả" : "Select all results"}</button></div>
      {candidates.length === 0 ? <div className="notice">{vi ? "Không có mục được ủy quyền. Chính sách hiện mặc định từ chối vì chưa có nguồn gốc an toàn." : "No authorized candidates. Policy remains default-deny because safe provenance is not available."}</div> : <ul className="candidate-list">{candidates.map(candidate => <li key={candidate.candidateId}><label><input type="checkbox" checked={selected.has(candidate.candidateId)} onChange={() => toggle(candidate)} /><span><strong>{candidate.relativePath}</strong><small>{presentPolicyValue(candidate.reason, language)} · {presentPolicyValue(candidate.risk, language)} · {candidate.logicalSizeBytes === null ? (vi ? "không rõ kích thước" : "unknown size") : `${candidate.logicalSizeBytes} bytes`}</small></span></label></li>)}</ul>}
      {discovery.exclusions.length > 0 && <details><summary>{vi ? `Mục bị loại trừ (${discovery.exclusions.length})` : `Excluded entries (${discovery.exclusions.length})`}</summary><ul className="audit-list">{discovery.exclusions.slice(0, 20).map(item => <li key={item.relativePath}><strong>{item.relativePath}</strong><span>{presentPolicyValue(item.reason, language)}</span></li>)}</ul></details>}
      <div className="optimization-summary">{vi ? "Đã chọn" : "Selected"} <strong>{selectedCandidates.length}</strong> · {vi ? "Kích thước tệp đã biết" : "Known file sizes"} <strong>{formatBytes(selectedSummary.knownBytes)}</strong>{selectedSummary.unknownCount > 0 && <span> · {selectedSummary.unknownCount} {vi ? "mục chưa biết kích thước" : "unknown-size items"}</span>}<Button disabled={busy || selectedCandidates.length === 0} onClick={() => void makePreview()}>{vi ? "Xem trước kế hoạch" : "Preview the plan"}</Button></div>
    </>}
    {preview && <div className="preview-card"><h3>{vi ? "Kế hoạch xem trước" : "Plan preview"}</h3><p>{vi ? "Hết hạn" : "Expires"} · {new Date(Number(preview.expiresAtMs)).toLocaleString(language)}</p><details><summary>{vi ? "Chi tiết kỹ thuật" : "Technical details"}</summary><p>{preview.previewId} · {preview.scopeId} · {preview.ruleVersion}</p></details><Button disabled={busy} onClick={() => void validate()}>{vi ? "Xác minh kế hoạch" : "Validate plan"}</Button></div>}
    {approval && <div className={approval.approved ? "notice" : "notice error"} role="status">{approval.approved ? (vi ? "Đã xác minh kế hoạch." : "Plan verified.") : (vi ? "Không thể xác minh kế hoạch." : "Plan verification failed.")}</div>}
    {error && <p className="notice error" role="alert">{vi ? "Không thể hoàn tất bước kiểm tra này." : "Milan could not complete this check."}</p>}
    <details className="atlas-card optimization-advanced"><summary>{vi ? "Chi tiết nâng cao" : "Advanced details"}</summary>
      <h3>{vi ? "Danh mục chính sách" : "Policy catalog"}</h3>{rules?.map(rule => <div className="rule-row" key={rule.stableId}><strong>{presentPolicyValue(rule.stableId, language)}</strong><span>{rule.enabled ? (vi ? "Đã bật" : "Enabled") : (vi ? "Chưa cho phép" : "Disallowed")}</span><small>{vi ? "Quy tắc dùng nguồn xác minh và phạm vi chỉ định." : rule.description}</small><code>{rule.stableId}</code></div>)}
      <h3>{vi ? "Nhật ký kiểm tra" : "Audit journal"}</h3>{audit.length === 0 ? <p className="muted">{vi ? "Chưa có sự kiện." : "No events yet."}</p> : <ul className="audit-list">{audit.slice(-10).map((event, index) => <li key={`${event.atMs}-${index}`}><strong>{event.kind}</strong><span>{event.outcome} · {event.reason}</span></li>)}</ul>}
    </details>
  </section>;
}
function metricText<T>(metric: Metric<T>, t: { unavailable: string; metricError: string }, render: (value: T) => string = String): string { return metric.status === "available" && metric.value !== null ? render(metric.value) : metric.status === "error" ? t.metricError : t.unavailable; }
function DeviceIdentity({ snapshot, t, android }: { snapshot: DeviceSnapshot; t: Texts; android: boolean }) {
  const details = [snapshot.operatingSystem.name.value, snapshot.cpu.brand.value,
    snapshot.memory.totalBytes.value === null ? null : `${formatBytes(snapshot.memory.totalBytes.value)} RAM`,
    android ? snapshot.device.model.value : null].filter(Boolean);
  return <div className="identity-panel"><p>{details.join(" · ") || t.unavailable}</p><details><summary>{t.hardware}</summary>
    <p>{t.os} · {metricText(snapshot.operatingSystem.version, t)} · {metricText(snapshot.operatingSystem.architecture, t)}
      {android && ` · ${t.api} ${metricText(snapshot.device.androidApiLevel, t)}`}</p></details></div>;
}

function OverviewDashboard({ snapshot, t, language, android, paused, onNavigate }: { snapshot: DeviceSnapshot; t: Texts; language: Language; android: boolean; paused: boolean; onNavigate: (view: View) => void }) {
  const [resources, setResources] = useState<ResourceReport | null>(null);
  const trendInFlight = useRef(false);
  useEffect(() => {
    let disposed = false;
    const sample = async () => {
      if (trendInFlight.current) return;
      trendInFlight.current = true;
      try { const report = await getResourceReport(); if (!disposed) setResources(report); }
      catch { if (!disposed) setResources(null); }
      finally { trendInFlight.current = false; }
    };
    const stop = startResourcePolling(sample, 8000, paused);
    return () => { disposed = true; stop(); };
  }, [paused]);
  const vi = language === "vi";
  const drives = snapshot.storage.map(drive => ({ drive, percent: calculateUsagePercent(
    drive.totalBytes.value !== null && drive.availableBytes.value !== null ? drive.totalBytes.value - drive.availableBytes.value : null, drive.totalBytes.value) }));
  const fullest = drives.filter(item => item.percent !== null).sort((a, b) => (b.percent ?? 0) - (a.percent ?? 0))[0];
  const warning = isNearlyFull(fullest?.percent ?? null);
  const memory = calculateUsagePercent(snapshot.memory.usedBytes.value, snapshot.memory.totalBytes.value);
  const percent = (value: number | null | undefined) => value == null ? "—" : `${value.toLocaleString(language, { maximumFractionDigits: 1 })}%`;
  const storagePercent = fullest?.percent != null && fullest.percent > 99.9 && fullest.percent < 100 ? `>${percent(99.9)}` : percent(fullest?.percent);
  const volumeLabel = fullest && (android ? (vi ? "Bộ nhớ trong" : "Internal storage") : fullest.drive.mountPoint.value);
  const history: TimedSample[] = (resources?.history ?? []).map(sample => ({ at: Number(sample.collectedAtMs), values: [sample.cpuUsagePercent.value, sample.memoryUsagePercent.value] }));
  const network = resources?.sample.networkReceiveBytesPerSecond.value;
  const graphics = snapshot.gpu.adapters.find(adapter => !adapter.software);
  return <div className="overview-dashboard">
    {warning && <div className="overview-warning" role="status"><AtlasIcon name="warning"/><div><strong>{t.warning}</strong><small>{volumeLabel && `${volumeLabel} · `}{t.warningHint}</small></div><Button onClick={() => onNavigate("storage")}>{vi ? "Xem dung lượng" : "View drives"}</Button></div>}
    <div className="overview-metrics">
      <MetricCard label={t.cpu} value={snapshot.cpu.usagePercent.status === "unsupported" ? t.unavailable : percent(snapshot.cpu.usagePercent.value)} percent={snapshot.cpu.usagePercent.value} />
      <MetricCard label={t.memory} value={percent(memory)} percent={memory} />
      <MetricCard label={t.battery} value={percent(snapshot.battery.levelPercent.value)} percent={snapshot.battery.levelPercent.value} detail={snapshot.battery.chargingStatus.value ? presentBatteryValue(snapshot.battery.chargingStatus.value, language) : t.unavailable} />
      <MetricCard label={t.storage} value={storagePercent} percent={fullest?.percent} warning={warning} detail={volumeLabel} />
    </div>
    <div className="overview-trends">
      <TimedChart title={vi ? "Hoạt động tài nguyên" : "Resource activity"} samples={history} series={[t.cpu, t.memory]} empty={vi ? "Chưa đủ mẫu để hiển thị xu hướng." : "Waiting for enough samples to show a trend."} language={language} maximum={100} />
      <section className="atlas-card overview-drives"><h2>{vi ? "Dung lượng ổ đĩa" : "Drive capacity"}</h2><VolumeList volumes={snapshot.storage} language={language} android={android} /></section>
    </div>
    <div className="overview-shortcuts">
      <Button onClick={() => onNavigate("assistant")}><span className="atlas-tile"><AtlasIcon name="assistant"/></span><span><strong>{vi ? "Hỏi Trợ lý Milan" : "Ask Milan Assistant"}</strong><small>{vi ? "Kiểm tra thiết bị hoặc giải thích kết quả" : "Inspect your device or explain a result"}</small></span><AtlasIcon name="arrow"/></Button>
      <Button onClick={() => onNavigate("resources")}><span className="atlas-tile"><AtlasIcon name="resources"/></span><span><strong>{t.resources}</strong><small>{t.network} {network == null ? t.unavailable : `${formatBytes(Math.round(network))}/s ↓`}{graphics?.name.value ? ` · ${graphics.name.value}` : ""}</small></span><AtlasIcon name="arrow"/></Button>
    </div>
  </div>;
}

function ResourceView({ language, paused, onPause }: { language: Language; paused: boolean; onPause: (value: boolean) => void }) {
  return <><ResourceCenter language={language} paused={paused} onPause={onPause} /><ProcessExplorer language={language} paused={paused} onPause={onPause} /></>;
}
export default App;
