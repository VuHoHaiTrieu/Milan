import { useEffect, useRef, useState, type FormEvent } from "react";
import { askDeviceAssistant, getDiagnosticReport, type AssistantResponse, type DiagnosticReport, type HealthAssessment, type Metric, type PlatformCapability } from "../../app/device";
import { presentAutomationStatus, presentCapabilityStatus, presentSeverity } from "../../app/presentation";
import { getOrCreateSharedRequest, type SharedRequestRef } from "../../app/asyncRequest";

export type OverviewView = "resources" | "storage" | "applications" | "battery";
type Language = "vi" | "en";
export function diagnosticReadErrorMessage(language: Language): string {
  return language === "vi" ? "Không thể đọc chẩn đoán thiết bị lúc này." : "Device diagnostics could not be read right now.";
}

export function assistantSuggestions(language: Language): string[] {
  return language === "vi"
    ? ["Thiết bị của tôi đang có vấn đề gì?", "RAM hiện tại thế nào?", "Ổ đĩa còn bao nhiêu dung lượng?", "Ứng dụng nào đang được quan sát?"]
    : ["What is happening with my device?", "How is memory usage?", "How much storage is available?", "Which applications are observed?"];
}

interface OverviewHealthPanelProps {
  language: Language;
  onNavigate: (view: OverviewView) => void;
  labels: {
    health: string;
    coverage: string;
    noFindings: string;
    capabilities: string;
    loading: string;
    resources: string;
    processes: string;
    battery: string;
    network: string;
    storage: string;
    unavailable: string;
  };
}

export default function OverviewHealthPanel({ language, onNavigate, labels }: OverviewHealthPanelProps) {
  const [capabilities, setCapabilities] = useState<PlatformCapability[] | null>(null);
  const [report, setReport] = useState<Awaited<ReturnType<typeof getDiagnosticReport>> | null>(null);
  const [assistantQuery, setAssistantQuery] = useState("");
  const [assistantResponse, setAssistantResponse] = useState<AssistantResponse | null>(null);
  const [assistantLoading, setAssistantLoading] = useState(false);
  const [assistantError, setAssistantError] = useState(false);
  const [diagnosticError, setDiagnosticError] = useState(false);
  const [diagnosticAttempt, setDiagnosticAttempt] = useState(0);
  const diagnosticRequest: SharedRequestRef<DiagnosticReport> = useRef(null);
  const assistantInFlight = useRef(false);
  const alive = useRef(true);

  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);

  useEffect(() => {
    let disposed = false;
    void getOrCreateSharedRequest(diagnosticRequest, getDiagnosticReport).then(next => {
      if (disposed || !alive.current) return;
      setReport(next);
      setCapabilities(next.capabilities);
      setDiagnosticError(false);
    }).catch(() => { if (!disposed && alive.current) setDiagnosticError(true); });
    return () => { disposed = true; };
  }, [diagnosticAttempt]);

  const health = report?.health;
  const vi = language === "vi";
  const stale = report !== null && Date.now() - Number(report.generatedAtMs) > 15000;
  async function askAssistant(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!assistantQuery.trim() || assistantLoading || assistantInFlight.current || !alive.current) return;
    assistantInFlight.current = true;
    setAssistantLoading(true);
    setAssistantError(false);
    try {
      const next = await askDeviceAssistant({ query: assistantQuery, language });
      if (alive.current) setAssistantResponse(next);
    } catch {
      if (alive.current) { setAssistantResponse(null); setAssistantError(true); }
    } finally {
      assistantInFlight.current = false;
      if (alive.current) setAssistantLoading(false);
    }
  }
  return <section className="panel health-panel" aria-labelledby="health-title">
    <div className="panel-heading"><h2 id="health-title">{labels.health}</h2><span>{health ? `${healthStatus(health.status, language)} · ${labels.coverage}: ${health.coveragePercent}%` : "—"}</span></div>
    {diagnosticError && <p className="notice error" role="alert">{diagnosticReadErrorMessage(language)} <button type="button" onClick={() => { setDiagnosticError(false); setDiagnosticAttempt(value => value + 1); }}>{language === "vi" ? "Thử lại" : "Retry"}</button></p>}
    {report && <p className={stale ? "muted stale" : "muted"}>{stale ? (vi ? "Dữ liệu chẩn đoán đã cũ" : "Diagnostic data is stale") : (vi ? "Dữ liệu chẩn đoán hiện tại" : "Current diagnostic data")} · {new Date(Number(report.generatedAtMs)).toLocaleTimeString(language)}</p>}
    {health?.findings.length ? <ul className="audit-list">{health.findings.map(finding => <li key={finding.id}><strong>{presentSeverity(finding.severity, language)}</strong><span>{finding.explanation} {finding.evidence}</span></li>)}</ul> : <p className="muted">{labels.noFindings}</p>}
    {health?.typedRecommendations.length ? <details><summary>{vi ? "Khuyến nghị theo bằng chứng" : "Evidence-based recommendations"}</summary><ul className="audit-list">{health.typedRecommendations.map(item => <li key={item.id}><strong>{presentSeverity(item.severity, language)}</strong><span>{item.title}: {item.evidence}</span></li>)}</ul></details> : null}
    {report?.automation.length ? <details><summary>{vi ? "Tín hiệu automation chỉ-đọc" : "Read-only automation signals"}</summary><ul className="audit-list">{report.automation.map(item => <li key={item.ruleId}><strong>{presentAutomationStatus(item.status, language)}</strong><span>{item.evidence}</span></li>)}</ul></details> : null}
    <h3>{labels.capabilities}</h3>
    {health?.processSummary && <p className="muted">{labels.processes}: {health.processSummary.observedCount} observed · {health.processSummary.returnedCount} shown · {presentCapabilityStatus(health.processSummary.capability.status, language)} <button type="button" onClick={() => onNavigate("resources")}>{vi ? "Mở tài nguyên" : "Open resources"}</button></p>}
    {health?.resourceSummary && <p className="muted">{labels.resources}: {health.resourceSummary.historyCount} bounded samples · {health.resourceSummary.capabilities.length} capability results</p>}
    {report && <details><summary>{vi ? "Tóm tắt thiết bị" : "Device summary"}</summary><div className="capability-list">
      <SummaryRow label={labels.battery} value={metricText(report.batterySummary.levelPercent, "%", labels.unavailable)} openLabel={vi ? "Mở pin" : "Open battery"} onOpen={() => onNavigate("battery")} />
      <SummaryRow label={labels.network} value={`${metricText(report.networkSummary.receiveBytesPerSecond, " B/s ↓", labels.unavailable)} · ${metricText(report.networkSummary.transmitBytesPerSecond, " B/s ↑", labels.unavailable)}`} openLabel={vi ? "Mở tài nguyên" : "Open resources"} onOpen={() => onNavigate("resources")} />
      <SummaryRow label={vi ? "Ứng dụng" : "Applications"} value={`${report.applicationSummary.returnedCount}/${report.applicationSummary.observedCount}`} openLabel={vi ? "Mở ứng dụng" : "Open applications"} onOpen={() => onNavigate("applications")} />
      <SummaryRow label={labels.storage} value={metricText(report.storageSummary.availableBytes, " bytes", labels.unavailable)} openLabel={vi ? "Mở lưu trữ" : "Open storage"} onOpen={() => onNavigate("storage")} />
    </div></details>}
    {report && <DiagnosticDetails report={report} language={language} unavailable={labels.unavailable} />}
    <div className="capability-list">{capabilities?.map((capability, index) => <div className="capability-row" key={`${capability.id}-${index}`}><strong>{capabilityLabel(capability.id, vi)}</strong><span>{capabilityStatus(capability.status, vi)}</span><small>{capability.evidence}</small></div>) ?? <p className="muted">{labels.loading}</p>}</div>
    <div className="assistant-box" aria-labelledby="assistant-title">
      <h3 id="assistant-title">{vi ? "Trợ lý thiết bị chỉ-đọc" : "Read-only device assistant"}</h3>
      <form onSubmit={askAssistant}>
        <div className="assistant-suggestions" aria-label={vi ? "Câu hỏi gợi ý" : "Suggested questions"}>
          {assistantSuggestions(language).map(suggestion => <button type="button" key={suggestion} onClick={() => setAssistantQuery(suggestion)}>{suggestion}</button>)}
        </div>
        <label htmlFor="assistant-query">{vi ? "Hỏi về trạng thái thiết bị" : "Ask about device status"}</label>
        <div className="inline-actions">
          <input id="assistant-query" value={assistantQuery} onChange={event => setAssistantQuery(event.target.value)} maxLength={512} placeholder={vi ? "Ví dụ: RAM hiện tại thế nào?" : "Example: How is memory usage?"} />
          <button type="submit" disabled={assistantLoading || !assistantQuery.trim()}>{assistantLoading ? labels.loading : (vi ? "Hỏi" : "Ask")}</button>
        </div>
      </form>
      {assistantError && <p className="notice error" role="alert">{vi ? "Không thể đọc dữ liệu trợ lý lúc này." : "The assistant could not read device evidence right now."}</p>}
      {assistantResponse && <div className="assistant-response" role="status"><strong>{assistantResponse.title}</strong><p>{assistantResponse.explanation}</p><ul>{assistantResponse.evidence.map((item, index) => <li key={`${index}-${item}`}>{item}</li>)}</ul>{assistantResponse.relatedView && ["resources", "storage", "applications", "battery"].includes(assistantResponse.relatedView) && <button type="button" onClick={() => onNavigate(assistantResponse.relatedView as OverviewView)}>{vi ? "Mở khu vực liên quan" : "Open related view"}</button>}</div>}
    </div>
  </section>;
}

function DiagnosticDetails({ report, language, unavailable }: { report: DiagnosticReport; language: Language; unavailable: string }) {
  const vi = language === "vi";
  const process = report.processSummary;
  const limitationCount = report.capabilities.filter(item => item.status !== "supported").length;
  return <details className="diagnostic-details">
    <summary>{vi ? "Báo cáo chẩn đoán chi tiết" : "Detailed diagnostic report"} · v{report.schemaVersion}</summary>
    <p className="muted">{vi ? "Tạo lúc" : "Generated"}: {new Date(Number(report.generatedAtMs)).toLocaleString(language)} · {vi ? "Độ bao phủ sức khỏe" : "Health coverage"}: {report.health.coveragePercent}%</p>
    <div className="diagnostic-report-grid">
      <ReportFact label={vi ? "Hệ điều hành" : "Operating system"} value={metricValue(report.snapshot.operatingSystem.name, unavailable)} />
      <ReportFact label="CPU" value={`${metricValue(report.snapshot.cpu.brand, unavailable)} · ${metricValue(report.snapshot.cpu.usagePercent, unavailable, value => `${value.toFixed(1)}%`)}`} />
      <ReportFact label="RAM" value={`${metricValue(report.snapshot.memory.usedBytes, unavailable, formatBytes)} / ${metricValue(report.snapshot.memory.totalBytes, unavailable, formatBytes)}`} />
      <ReportFact label={vi ? "Lưu trữ" : "Storage"} value={`${report.storageSummary.volumeCount} ${vi ? "ổ" : "volumes"} · ${metricValue(report.storageSummary.availableBytes, unavailable, formatBytes)} ${vi ? "khả dụng" : "available"}`} />
      <ReportFact label={vi ? "Pin" : "Battery"} value={`${metricValue(report.batterySummary.levelPercent, unavailable, value => `${value.toFixed(0)}%`)} · ${metricValue(report.batterySummary.healthStatus, unavailable)}`} />
      <ReportFact label={vi ? "Mạng" : "Network"} value={`${report.networkSummary.interfaceCount} ${vi ? "giao diện" : "interfaces"} · ${metricValue(report.networkSummary.receiveBytesPerSecond, unavailable, value => `${formatBytes(value)}/s ↓`)}`} />
      <ReportFact label={vi ? "Ứng dụng" : "Applications"} value={`${report.applicationSummary.returnedCount}/${report.applicationSummary.observedCount}${report.applicationSummary.truncated ? " · truncated" : ""}`} />
      <ReportFact label={vi ? "Tiến trình" : "Processes"} value={process ? `${process.returnedCount}/${process.observedCount}${process.truncated ? " · truncated" : ""}` : unavailable} />
    </div>
    <h4>{vi ? "Giới hạn và khả năng" : "Capabilities and limitations"}</h4>
    <p className="muted">{limitationCount === 0 ? (vi ? "Không có giới hạn được báo cáo." : "No limitations reported.") : (vi ? `${limitationCount} khả năng không được hỗ trợ đầy đủ.` : `${limitationCount} capabilities are not fully supported.`)}</p>
    <ul className="audit-list">{report.capabilities.map((capability, index) => <li key={`${capability.id}-${index}`}><strong>{capabilityLabel(capability.id, vi)} · {capabilityStatus(capability.status, vi)}</strong><span>{capability.evidence}{capability.reason ? ` · ${capability.reason}` : ""}</span></li>)}</ul>
  </details>;
}

function ReportFact({ label, value }: { label: string; value: string }) {
  return <div className="report-fact"><strong>{label}</strong><span>{value}</span></div>;
}

function metricValue<T>(metric: Metric<T>, unavailable: string, format: (value: T) => string = value => String(value)) {
  return metric.value === null ? unavailable : format(metric.value);
}

export function formatBytes(value: number) {
  if (!Number.isFinite(value) || value < 0) return "—";
  if (value < 1024) return `${value} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let scaled = value;
  let unit = "B";
  for (const next of units) {
    scaled /= 1024;
    unit = next;
    if (scaled < 1024 || next === "TB") break;
  }
  return `${scaled.toFixed(scaled >= 10 ? 0 : 1)} ${unit}`;
}

export function capabilityStatus(status: PlatformCapability["status"], vi: boolean) {
  const labels: Record<PlatformCapability["status"], [string, string]> = {
    supported: ["Được hỗ trợ", "Supported"],
    partiallySupported: ["Hỗ trợ một phần", "Partially supported"],
    permissionRequired: ["Cần quyền", "Permission required"],
    unsupported: ["Không hỗ trợ", "Unsupported"],
    unavailable: ["Chưa khả dụng", "Unavailable"],
    error: ["Lỗi", "Error"],
  };
  return labels[status][vi ? 0 : 1];
}

function capabilityLabel(id: string, vi: boolean) {
  if (!vi) return id;
  const labels: Record<string, string> = {
    cpu: "CPU",
    memory: "Bộ nhớ",
    storage: "Lưu trữ",
    battery: "Pin",
    network: "Mạng",
    applications: "Ứng dụng",
    processes: "Tiến trình",
    gpu: "Đồ họa",
  };
  return labels[id] ?? id;
}

function SummaryRow({ label, value, openLabel, onOpen }: { label: string; value: string; openLabel: string; onOpen: () => void }) {
  return <div className="capability-row"><strong>{label}</strong><span>{value}</span><button type="button" onClick={onOpen}>{openLabel}</button></div>;
}

function metricText<T>(metric: Metric<T>, suffix: string, unavailable: string) {
  return metric.value === null ? unavailable : `${metric.value}${suffix}`;
}

export function healthStatus(status: HealthAssessment["status"], language: Language) {
  const labels: Record<HealthAssessment["status"], [string, string]> = {
    healthy: ["Khỏe", "Healthy"],
    attentionRequired: ["Cần chú ý", "Attention required"],
    warning: ["Cảnh báo", "Warning"],
    critical: ["Nghiêm trọng", "Critical"],
    unknown: ["Chưa rõ", "Unknown"],
    insufficientData: ["Thiếu dữ liệu", "Insufficient data"],
  };
  return labels[status][language === "vi" ? 0 : 1];
}
